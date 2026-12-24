#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::combat_tests::dog;
use super::demo::open_map;
use super::npc::{Npc, Rng};
use super::player::ConnId;
use super::scene::{Fight, ItemInfo, NpcLife, Scene, SceneNpc, SceneObject, WorkSpot};
use super::skills_tests::changed;
use super::work_fixture::{id_of, shipped};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;
use shared::stats::StatId;

// Content ids, so that the scripts know these things; `world` checks them against the content.
pub(super) const SCRAP: u32 = 2;
pub(super) const BAR: u32 = 17;
pub(super) const FISH: u32 = 18;
const JUNK: u32 = 8;
pub(super) const HEAP: u32 = 2;
const SPOT_NPC: u32 = 11;
/// The spot is the only NPC.
pub(super) const SPOT: u32 = 1;
pub(super) const TURN: u32 = 4 * TICKS_PER_BEAT as u32;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// A heap east of (32, 32) that needs a bar, and a spot in the water west of it that needs nothing.
pub(super) fn parts() -> (Scene, CollisionMap) {
    let item = |name: &str| ItemInfo {
        name: name.into(),
        stackable: false,
        weight_g: 100,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    for (key, id) in [
        ("item.scrap_steel", SCRAP),
        ("item.pry_bar", BAR),
        ("item.raw_eel", FISH),
        ("item.rag", JUNK),
        ("object.slag_heap", HEAP),
        ("npc.fishing_spot", SPOT_NPC),
    ] {
        assert_eq!(id_of(key), id, "{key}");
    }
    let spot_of = |option: &str| WorkSpot {
        options: vec![option.into()],
        moved: None,
    };
    let heap = SceneObject {
        when: None,
        also: Vec::new(),
        footprint: Footprint {
            x: 33,
            y: 32,
            width: 1,
            length: 1,
            plane: 0,
        },
        rot: 0,
        standable: false,
        options: vec!["Salvage".into()],
        work: Some(spot_of("Salvage")),
    };
    let spot = SceneNpc {
        when: None,
        npc: SPOT_NPC,
        name: "Fishing spot".into(),
        pos: t(31, 32),
        size: 1,
        options: vec!["Fish".into()],
        life: NpcLife {
            work: Some(spot_of("Fish")),
            ..NpcLife::default()
        },
    };
    let scene = Scene {
        items: [
            (SCRAP, item("scrap_steel")),
            (BAR, item("pry_bar")),
            (FISH, item("raw_eel")),
            (JUNK, item("junk")),
        ]
        .into(),
        objects: [((HEAP, 33, 32, 0), heap)].into(),
        npcs: vec![spot],
        ..Scene::default()
    };
    let mut map = open_map();
    map.add(t(33, 32), CollisionFlags::BLOCKED);
    map.add(t(31, 32), CollisionFlags::BLOCKED | CollisionFlags::WATER);
    (scene, map)
}

pub(super) fn world(level: u8, chance: u8) -> TestWorld {
    world_with(level, chance, "")
}

/// `more` is added to the heap's `gather` table.
fn world_with(level: u8, chance: u8, more: &str) -> TestWorld {
    let (scene, map) = parts();
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let gather = |stat: &str, level: u8, item: &str, tool: &str| {
        format!(
            "gather = {{ stat = \"{stat}\", level = {level}, xp = 15, item = \"{item}\"{tool}, \
             chance = [{chance}, {chance}] }}"
        )
    };
    let heap = gather(
        "stat.salvaging",
        level,
        "item.scrap_steel",
        &format!(", tool = \"item.pry_bar\"{more}"),
    );
    let spot = gather("stat.fishing", 1, "item.raw_eel", "");
    let scripts = shipped(&[("object.slag_heap", heap), ("npc.fishing_spot", spot)]);
    w.world.set_scripts_quietly(scripts, None);
    w
}

pub(super) fn salvage(w: &mut TestWorld, conn: ConnId) {
    let msg = ClientMessage::InteractObject {
        object: HEAP,
        x: 33,
        y: 32,
        option: 0,
        run: false,
    };
    w.send(conn, msg);
}

pub(super) fn fish(w: &mut TestWorld, conn: ConnId) {
    let msg = ClientMessage::InteractNpc {
        entity: SPOT,
        option: 0,
        run: false,
    };
    w.send(conn, msg);
}

/// A player beside both, carrying a bar.
pub(super) fn ready(w: &mut TestWorld) -> ConnId {
    let c = w.join_carrying(t(32, 32), &[(0, BAR, 1)]);
    w.step(1);
    c
}

pub(super) fn held(w: &TestWorld, conn: ConnId, item: u32) -> usize {
    let id = w.world.player_for(conn).unwrap();
    let inventory = w.world.inventory(id);
    inventory.iter().filter(|s| s.item == item).count()
}

pub(super) fn texts(out: &[Outbound], conn: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The `Working` messages `conn` got, as (entity, tile).
fn working(out: &[Outbound], conn: ConnId) -> Vec<(u32, Option<TileCoord>)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::Working { entity, at } => Some((entity, at)),
            _ => None,
        })
        .collect()
}

#[test]
fn one_comes_out_each_turn_with_xp_and_a_saved_audit_line() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    let me = w.world.player_for(c).unwrap().0;
    salvage(&mut w, c);
    let out = w.step(1);
    assert_eq!(texts(&out, c), ["You start salvaging."]);
    assert_eq!(working(&out, c), [(me, Some(t(33, 32)))]);
    w.step(TURN - 1);
    assert_eq!(held(&w, c, SCRAP), 0, "not before the turn is up");
    w.world.drain_saves();
    let out = w.step(1);
    assert_eq!(held(&w, c, SCRAP), 1);
    assert_eq!(texts(&out, c), ["You salvage some scrap steel."]);
    let save = w.world.drain_saves().pop().unwrap();
    assert_eq!(changed(&save.snapshot().skills), [(0, 15)]);
    let line = &save.audit[0];
    assert_eq!((line.item, line.count, line.reason), (SCRAP, 1, "gather"));
    w.step(TURN);
    assert_eq!(held(&w, c, SCRAP), 2, "and again");
}

#[test]
fn fishing_works_the_same_from_the_bank() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    fish(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["You start fishing."]);
    let out = w.step(TURN);
    assert_eq!(held(&w, c, FISH), 1);
    assert_eq!(texts(&out, c), ["You catch an eel."]);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(w.world.level(id, StatId::FISHING), 1);
    assert_eq!(w.world.level(id, StatId::SALVAGING), 1);
}

#[test]
fn a_missed_turn_gives_nothing_and_the_same_run_gives_the_same_result() {
    let run = || {
        let mut w = world(1, 50);
        let c = ready(&mut w);
        salvage(&mut w, c);
        w.step(1 + 20 * TURN);
        (held(&w, c, SCRAP), w.world.digest())
    };
    let (got, digest) = run();
    assert!(got > 0 && got < 20, "{got} of 20 turns");
    assert_eq!(run(), (got, digest));
}

#[test]
fn too_low_a_level_no_tool_or_no_room_never_starts() {
    let mut w = world(5, 100);
    let c = ready(&mut w);
    salvage(&mut w, c);
    let out = w.step(TURN + 1);
    assert_eq!(
        texts(&out, c),
        ["You need a Salvaging level of 5 to do that."]
    );
    assert_eq!((held(&w, c, SCRAP), working(&out, c)), (0, Vec::new()));

    let mut w = world(1, 100);
    let c = w.join_as("Empty", t(32, 32));
    w.step(1);
    salvage(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["You need a pry bar."]);

    let mut w = world(1, 100);
    let full: Vec<(u8, u32, u32)> = (0..28)
        .map(|slot| (slot, if slot == 0 { BAR } else { JUNK }, 1))
        .collect();
    let c = w.join_carrying(t(32, 32), &full);
    w.step(1);
    salvage(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["Your inventory is full."]);
}

#[test]
fn a_worn_tool_counts() {
    let mut w = world(1, 100);
    let c = w.join_wearing(&[(5, BAR)]);
    w.step(1);
    salvage(&mut w, c);
    w.step(1 + TURN);
    assert_eq!(held(&w, c, SCRAP), 1);
}

#[test]
fn losing_the_tool_stops_it_at_the_next_turn() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    salvage(&mut w, c);
    w.step(1);
    w.send(c, ClientMessage::DropItem { slot: 0 });
    let out = w.step(TURN);
    assert_eq!(texts(&out, c), ["You need a pry bar."]);
    assert_eq!(held(&w, c, SCRAP), 0);
    let me = w.world.player_for(c).unwrap().0;
    assert_eq!(working(&out, c), [(me, None)]);
}

#[test]
fn filling_the_inventory_stops_it() {
    let mut w = world(1, 100);
    let nearly: Vec<(u8, u32, u32)> = (0..27)
        .map(|slot| (slot, if slot == 0 { BAR } else { JUNK }, 1))
        .collect();
    let c = w.join_carrying(t(32, 32), &nearly);
    w.step(1);
    salvage(&mut w, c);
    let out = w.step(1 + TURN);
    assert_eq!(held(&w, c, SCRAP), 1);
    assert_eq!(
        texts(&out, c)[1..],
        ["You salvage some scrap steel.", "Your inventory is full."]
    );
    assert!(texts(&w.step(2 * TURN), c).is_empty());
}

#[test]
fn clicking_again_neither_hurries_nor_restarts_it() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    salvage(&mut w, c);
    let mut said = Vec::new();
    for _ in 0..=TURN {
        said.extend(texts(&w.step(1), c));
        salvage(&mut w, c);
    }
    assert_eq!(held(&w, c, SCRAP), 1);
    assert_eq!(
        said,
        ["You start salvaging.", "You salvage some scrap steel."]
    );
}

#[test]
fn walking_away_or_turning_to_something_else_stops_it() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    let me = w.world.player_for(c).unwrap().0;
    salvage(&mut w, c);
    w.step(1);
    w.walk(c, 32, 35, false);
    let out = w.step(3 * TURN);
    assert_eq!(working(&out, c), [(me, None)]);
    assert_eq!(held(&w, c, SCRAP), 0);

    salvage(&mut w, c);
    w.step(30);
    fish(&mut w, c);
    w.step(30 + 2 * TURN);
    assert_eq!(held(&w, c, SCRAP), 0, "left before the first turn");
    assert!(held(&w, c, FISH) > 0);
}

#[test]
fn others_see_who_is_working_when_they_arrive_and_when_it_stops() {
    let mut w = world(1, 100);
    let c = ready(&mut w);
    let me = w.world.player_for(c).unwrap().0;
    salvage(&mut w, c);
    w.step(1);
    let other = w.join_as("Late", t(32, 34));
    let out = w.step(1);
    assert_eq!(working(&out, other), [(me, Some(t(33, 32)))]);
    w.walk(c, 32, 33, false);
    let out = w.step(1);
    assert_eq!(working(&out, other), [(me, None)]);
}

#[test]
fn two_on_one_heap_each_keep_their_own_time() {
    let mut w = world(1, 100);
    let a = ready(&mut w);
    salvage(&mut w, a);
    w.step(TURN / 2);
    let b = w.join_carrying(t(33, 31), &[(0, BAR, 1)]);
    w.step(1);
    salvage(&mut w, b);
    w.step(TURN / 2);
    assert_eq!((held(&w, a, SCRAP), held(&w, b, SCRAP)), (1, 0));
    w.step(TURN / 2 + 1);
    assert_eq!((held(&w, a, SCRAP), held(&w, b, SCRAP)), (1, 1));
}

/// The `Exhausted` messages `conn` got: how many things emptied, and how many filled.
fn emptied(out: &[Outbound], conn: ConnId) -> Vec<(usize, usize)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Exhausted { added, removed } => {
                for (object, at) in added.iter().chain(removed) {
                    assert_eq!((*object, *at), (HEAP, t(33, 32)));
                }
                Some((added.len(), removed.len()))
            }
            _ => None,
        })
        .collect()
}

const EMPTY: &str = "There is nothing left worth taking. Give it time.";
/// Each item is the last, and it takes ten beats to fill again.
const LAST: &str = ", runs_dry = { one_in = 1, beats = 10 }";

#[test]
fn a_heap_runs_dry_for_everyone_and_fills_again() {
    let mut w = world_with(1, 100, LAST);
    let a = ready(&mut w);
    let b = w.join_carrying(t(33, 31), &[(0, BAR, 1)]);
    w.step(1);
    salvage(&mut w, a);
    salvage(&mut w, b);
    let out = w.step(TURN + 1);
    // One of them got the last piece; the other, whose turn ended on the same tick, was told instead.
    assert_eq!(held(&w, a, SCRAP) + held(&w, b, SCRAP), 1);
    for conn in [a, b] {
        assert!(texts(&out, conn).contains(&EMPTY.to_string()));
        assert_eq!(emptied(&out, conn), [(1, 0)]);
    }
    // Nobody can start on it while it is empty.
    salvage(&mut w, b);
    let out = w.step(TURN + 1);
    assert_eq!(texts(&out, b), [EMPTY]);
    assert_eq!(held(&w, a, SCRAP) + held(&w, b, SCRAP), 1);
    // Full again: everyone hears, and it can be worked.
    let out = w.step(10 * TICKS_PER_BEAT as u32);
    assert_eq!(emptied(&out, a), [(0, 1)]);
    salvage(&mut w, b);
    w.step(TURN + 1);
    assert_eq!(held(&w, a, SCRAP) + held(&w, b, SCRAP), 2);
}

#[test]
fn who_joins_later_is_told_what_is_empty() {
    let mut w = world_with(1, 100, LAST);
    let a = ready(&mut w);
    salvage(&mut w, a);
    w.step(TURN + 1);
    let late = w.join_as("Late", t(20, 20));
    let out = w.step(1);
    assert_eq!(emptied(&out, late), [(1, 0)]);
}

#[test]
fn a_heap_that_says_nothing_never_runs_out() {
    let mut w = world(1, 100);
    let a = ready(&mut w);
    salvage(&mut w, a);
    let out = w.step(12 * TURN + 1);
    assert_eq!(held(&w, a, SCRAP), 12);
    assert_eq!(emptied(&out, a), []);
}

/// A heap that can be pried or ripped, with these ways, and someone beside it with a bar and `more` in the pack.
fn two_ways(ways: &str, more: &[(u8, u32, u32)]) -> (TestWorld, ConnId) {
    let (mut scene, map) = parts();
    let heap = scene.objects.get_mut(&(HEAP, 33, 32, 0)).unwrap();
    heap.options = vec!["Pry".into(), "Rip".into()];
    heap.work = Some(WorkSpot {
        options: heap.options.clone(),
        moved: None,
    });
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let heap = format!(
        "gather = {{ stat = \"stat.salvaging\", level = 1, xp = 15, item = \"item.scrap_steel\", \
         tool = \"item.pry_bar\", chance = [100, 100], ways = {ways} }}"
    );
    let scripts = shipped(&[("object.slag_heap", heap)]);
    w.world.set_scripts_quietly(scripts, None);
    let mut pack = vec![(0, BAR, 1)];
    pack.extend_from_slice(more);
    let c = w.join_carrying(t(32, 32), &pack);
    w.step(1);
    (w, c)
}

fn work(w: &mut TestWorld, conn: ConnId, option: u8) {
    let msg = ClientMessage::InteractObject {
        object: HEAP,
        x: 33,
        y: 32,
        option,
        run: false,
    };
    w.send(conn, msg);
}

#[test]
fn each_way_brings_what_it_says_in_the_time_it_says() {
    let ways = "{ Pry = {}, Rip = { count = 2, turn_beats = 2 } }";
    let (mut w, c) = two_ways(ways, &[]);
    work(&mut w, c, 0);
    w.step(1 + TURN);
    assert_eq!(held(&w, c, SCRAP), 1);
    let (mut w, c) = two_ways(ways, &[]);
    work(&mut w, c, 1);
    w.step(1);
    w.world.drain_saves();
    w.step(TURN / 2);
    assert_eq!(held(&w, c, SCRAP), 2);
    let save = w.world.drain_saves().pop().unwrap();
    assert_eq!(
        changed(&save.snapshot().skills),
        [(0, 30)],
        "XP is for each"
    );
    let gained: i64 = save.audit.iter().map(|line| line.count).sum();
    assert_eq!(gained, 2);
}

#[test]
fn asking_for_the_other_way_changes_to_it_and_for_the_same_changes_nothing() {
    let (mut w, c) = two_ways("{ Pry = {}, Rip = { count = 2 } }", &[]);
    work(&mut w, c, 0);
    w.step(TURN / 2);
    work(&mut w, c, 0);
    w.step(1 + TURN / 2);
    assert_eq!(held(&w, c, SCRAP), 1, "the same way was not started over");
    work(&mut w, c, 1);
    w.step(1 + TURN);
    assert_eq!(held(&w, c, SCRAP), 3);
}

#[test]
fn with_room_for_one_a_way_that_brings_two_brings_one() {
    let more: Vec<_> = (1..27).map(|slot| (slot, JUNK, 1)).collect();
    let (mut w, c) = two_ways("{ Rip = { count = 2 }, Pry = {} }", &more);
    work(&mut w, c, 1);
    let out = w.step(1 + TURN);
    assert_eq!(held(&w, c, SCRAP), 1);
    assert!(texts(&out, c).contains(&"Your inventory is full.".to_string()));
}

#[test]
fn a_loud_way_asks_who_heard_and_a_quiet_one_does_not() {
    let said = |option: u8| {
        let (mut w, c) = two_ways("{ Pry = {}, Rip = { noise = 8 } }", &[]);
        let rat = SceneNpc {
            npc: id_of("npc.tower_rat"),
            pos: t(36, 32),
            options: vec!["Attack".into()],
            life: NpcLife {
                fight: Some(Fight {
                    sight: 1,
                    leash: 8,
                    ..dog()
                }),
                ..NpcLife::default()
            },
            ..parts().0.npcs.remove(0)
        };
        let mut rng = Rng(1);
        w.world.npcs.insert(77, Npc::new(rat, &mut rng));
        work(&mut w, c, option);
        let out = w.step(1 + TURN);
        let heard = texts(&out, c).contains(&"Something heard that.".to_string());
        (heard, w.world.npcs[&77].creature.target.is_some())
    };
    assert_eq!(said(0), (false, false));
    assert_eq!(said(1), (true, true));
}
