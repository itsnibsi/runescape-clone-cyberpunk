//! The `work` event and the verbs a work script uses: `animate`, `room`, `tool`, and `*` for options (cut 5, step 2).
//! The turn clock is still Rust's when no script takes the work (`gather_tests` and `work_golden_tests` pin that).
use super::demo::open_map;
use super::gather_tests::texts;
use super::player::ConnId;
use super::scene::{Gather, ItemInfo, NpcLife, Record, Scene, SceneNpc, SceneObject};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;
use shared::stats::StatId;
use std::path::PathBuf;

/// Not a content id, so the event key names no object.
const HEAP: u32 = 60_000;
const SPOT: u32 = 1;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn content() -> Content {
    Content::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")).unwrap()
}

/// The content id of an item key.
fn id_of(key: &str) -> u32 {
    content().ids.id(key).unwrap()
}

fn host(code: &str) -> ScriptHost {
    let sources = [ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    }];
    ScriptHost::load(&sources, &content()).unwrap()
}

/// A heap east of (32, 32) to salvage and a fishing spot west of it, with the real ids of scrap and a pry bar; `code`
/// is the world's only script.
fn world(code: &str) -> (TestWorld, ConnId) {
    world_of(Some(code), [100, 100], 1, true)
}

/// The same, with the numbers of a gather: its chance, the level the heap needs and whether it needs the bar. No
/// `code` leaves the work to the Rust turn clock.
pub(super) fn world_of(
    code: Option<&str>,
    chance: [u8; 2],
    level: u8,
    needs_bar: bool,
) -> (TestWorld, ConnId) {
    let (scrap, bar) = (id_of("item.scrap_steel"), id_of("item.pry_bar"));
    let item = |name: &str, stackable| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let gather = |stat, item, level, tool| Gather {
        stat,
        level,
        xp: 15,
        item,
        tool,
        chance,
    };
    let heap = SceneObject {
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
        gather: Some(gather(
            StatId::SALVAGING,
            scrap,
            level,
            needs_bar.then_some(bar),
        )),
    };
    let spot = SceneNpc {
        npc: 7,
        name: "Fishing spot".into(),
        pos: t(31, 32),
        size: 1,
        options: vec!["Fish".into()],
        life: NpcLife {
            gather: Some(gather(StatId::FISHING, scrap, 1, None)),
            ..NpcLife::default()
        },
    };
    let scene = Scene {
        items: [
            (scrap, item("scrap_steel", false)),
            (bar, item("pry_bar", false)),
        ]
        .into(),
        objects: [((HEAP, 33, 32, 0), heap)].into(),
        npcs: vec![spot],
        record: Record {
            gathered: content().ids.id("var.record_gathered"),
            ..Default::default()
        },
        ..Scene::default()
    };
    let mut map = open_map();
    map.add(t(33, 32), CollisionFlags::BLOCKED);
    map.add(t(31, 32), CollisionFlags::BLOCKED | CollisionFlags::WATER);
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let c = w.join_carrying(t(32, 32), &[(0, bar, 1)]);
    w.step(1);
    if let Some(code) = code {
        w.world.set_scripts(host(code));
    }
    (w, c)
}

fn salvage(w: &mut TestWorld, c: ConnId) {
    let msg = ClientMessage::InteractObject {
        object: HEAP,
        x: 33,
        y: 32,
        option: 0,
        run: false,
    };
    w.send(c, msg);
}

fn held(w: &TestWorld, c: ConnId, item: &str) -> usize {
    let id = w.world.player_for(c).unwrap();
    let inventory = w.world.inventory(id);
    inventory.iter().filter(|s| s.item == id_of(item)).count()
}

/// The `Working` messages `c` got, as (entity, tile).
fn working(out: &[Outbound], c: ConnId) -> Vec<(u32, Option<TileCoord>)> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match o.msg {
            ServerMessage::Working { entity, at } => Some((entity, at)),
            _ => None,
        })
        .collect()
}

/// One turn of ten ticks: look, wait, then one scrap and 15 XP.
const GATHER_ONCE: &str = "
on_event('work:*', function(e)
    animate('work')
    message('start ' .. e.option .. ' ' .. e.target.kind)
    wait_ticks(10)
    if exchange({ give = { ['item.scrap_steel'] = 1 } }) then
        add_xp('stat.salvaging', 15)
        message('got one')
    end
end)";

#[test]
fn a_work_handler_gathers_once_after_its_wait_and_shows_the_work() {
    let (mut w, c) = world(GATHER_ONCE);
    let me = w.world.player_for(c).unwrap().0;
    salvage(&mut w, c);
    let out = w.step(1);
    assert_eq!(
        texts(&out, c),
        ["start Salvage object"],
        "not the Rust start line"
    );
    assert_eq!(working(&out, c), [(me, Some(t(33, 32)))]);
    let out = w.step(9);
    assert_eq!(
        held(&w, c, "item.scrap_steel"),
        0,
        "not before the wait is up"
    );
    assert_eq!(texts(&out, c), Vec::<String>::new());
    let out = w.step(1);
    assert_eq!(texts(&out, c), ["got one"]);
    assert_eq!(held(&w, c, "item.scrap_steel"), 1);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(w.world.players[&id].skills[StatId::SALVAGING.index()], 15);
    // The handler ended in that tick, so the player is no longer shown working.
    assert_eq!(working(&out, c), [(me, None)]);
    assert!(w.world.runs.is_empty());
}

#[test]
fn a_spot_is_worked_by_the_same_event_with_a_creature_for_target() {
    let (mut w, c) = world(GATHER_ONCE);
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: SPOT,
            option: 0,
            run: false,
        },
    );
    assert_eq!(texts(&w.step(1), c), ["start Fish npc"]);
}

#[test]
fn walking_away_ends_the_work_and_says_why() {
    let code = "
on_event('work:*', function(e)
    animate('work')
    wait_ticks(10)
    message('too late')
end)
on_event('interrupt', function(e) message('ended ' .. e.reason .. ' ' .. e.key) end)";
    let (mut w, c) = world(code);
    let me = w.world.player_for(c).unwrap().0;
    salvage(&mut w, c);
    w.step(4);
    w.walk(c, 25, 32, false);
    let out = w.step(30);
    assert_eq!(texts(&out, c), ["ended moved work:"]);
    assert_eq!(held(&w, c, "item.scrap_steel"), 0);
    assert!(w.world.runs.is_empty());
    assert_eq!(working(&out, c), [(me, None)]);
}

#[test]
fn asking_for_the_same_thing_again_changes_nothing_but_another_thing_restarts() {
    let (mut w, c) = world(GATHER_ONCE);
    salvage(&mut w, c);
    w.step(4);
    salvage(&mut w, c);
    let out = w.step(10);
    assert_eq!(
        texts(&out, c),
        ["got one"],
        "one turn, on the first request's clock"
    );
    let (mut w, c) = world(GATHER_ONCE);
    salvage(&mut w, c);
    w.step(4);
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: SPOT,
            option: 0,
            run: false,
        },
    );
    let out = w.step(1);
    assert_eq!(
        texts(&out, c),
        ["start Fish npc"],
        "the new target starts afresh"
    );
    assert_eq!(w.world.runs.len(), 1);
}

#[test]
fn room_and_tool_answer_what_the_pack_and_the_worn_gear_hold() {
    let code = "
on_event('work:*', function(e)
    message('tool ' .. tostring(tool('item.pry_bar')) .. ' ' .. tostring(tool('item.scrap_steel')))
    message('room ' .. tostring(room('item.scrap_steel')))
end)";
    let (mut w, c) = world(code);
    salvage(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["tool true false", "room true"]);
    // A full pack has no room.
    let (mut w, c) = world(code);
    let id = w.world.player_for(c).unwrap();
    let scrap = id_of("item.scrap_steel");
    for _ in 0..27 {
        assert!(
            w.world
                .players
                .get_mut(&id)
                .unwrap()
                .inventory
                .add(scrap, 1, false)
        );
    }
    salvage(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["tool true true", "room false"]);
}

#[test]
fn on_object_and_on_npc_take_any_with_a_star() {
    let code = "
on_event('work:*', function(e) message('work') end)
on_object('*', 'Salvage', function(e) message('any object') end)";
    // Work wins for work options; `*` is what an option with no work behind it falls to.
    let (mut w, c) = world(code);
    salvage(&mut w, c);
    assert_eq!(texts(&w.step(1), c), ["work"]);
    let host = host(
        "on_npc('*', 'Talk to', function(e) message('any npc') end)
         on_object('*', 'Salvage', function(e) message('any object') end)",
    );
    assert!(host.handles(1, "Talk to"));
    assert!(!host.handles(1, "Fish"));
    assert!(host.handles_object(999, "Salvage"));
    assert!(!host.handles_object(999, "Open"));
}

#[test]
fn a_work_key_names_a_known_object_or_npc_or_star_and_never_a_player() {
    let c = content();
    let sources = |code: &str| {
        [ScriptSource {
            name: "t.luau".into(),
            code: code.into(),
        }]
        .map(|s| ScriptHost::load(&[s], &c).map(|_| ()))
        .into_iter()
        .next()
        .unwrap()
    };
    assert!(sources("on_event('work:*', function() end)").is_ok());
    assert!(sources("on_event('work:player', function() end)").is_err());
    assert!(sources("on_event('work:object.no_such_thing', function() end)").is_err());
}

// -- Gathering as the shipped script (cut 5, step 3): the same world, once on the Rust turn clock and once on
// `skills/gather.luau`, must say, give and teach the same on the same ticks.

fn shipped_gather() -> ScriptHost {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let all = crate::script::read_sources(&root).unwrap();
    let only: Vec<_> = all
        .into_iter()
        .filter(|s| s.name.ends_with("skills/gather.luau") || s.name.ends_with("shared/words.luau"))
        .collect();
    assert_eq!(only.len(), 2, "the gather script and its words");
    ScriptHost::load(&only, &content()).unwrap()
}

/// What a run said (tick and text), what is held and gained, after `ticks` ticks of salvaging or fishing.
fn gather_run(
    scripted: bool,
    chance: [u8; 2],
    level: u8,
    bar: bool,
    fish: bool,
    ticks: u64,
) -> String {
    let (mut w, c) = world_of(None, chance, level, true);
    if scripted {
        w.world.set_scripts(shipped_gather());
    }
    if !bar {
        // The bar the world gave is put away, so that the heap's tool is missing.
        let id = w.world.player_for(c).unwrap();
        w.world.players.get_mut(&id).unwrap().inventory.remove(0, 1);
    }
    if fish {
        w.send(
            c,
            ClientMessage::InteractNpc {
                entity: SPOT,
                option: 0,
                run: false,
            },
        );
    } else {
        salvage(&mut w, c);
    }
    let mut said = String::new();
    w.world.drain_saves();
    for tick in 0..ticks {
        let out = w.step(1);
        for text in texts(&out, c) {
            said += &format!("{tick}: {text}\n");
        }
        // What is kept: the audit, and the pack and XP saved with it.
        for save in w.world.drain_saves() {
            let audit: Vec<_> = save
                .audit
                .iter()
                .map(|a| (a.item, a.count, a.reason))
                .collect();
            if !audit.is_empty() {
                let kept = (&save.snapshot.inventory, &save.snapshot.skills);
                said += &format!("{tick}: saved {audit:?} {kept:?}\n");
            }
        }
    }
    let id = w.world.player_for(c).unwrap();
    let player = &w.world.players[&id];
    let xp: Vec<u32> = player.skills.clone();
    let record = w.world.var(id, id_of("var.record_gathered"), 0);
    format!(
        "{said}scrap {} xp {xp:?} record {record}",
        held(&w, c, "item.scrap_steel")
    )
}

#[test]
fn the_gather_script_does_what_the_rust_turn_clock_does() {
    let cases = [
        ([100, 100], 1, true, false, 300),
        ([50, 50], 1, true, false, 900),
        ([20, 60], 1, true, true, 900),
        ([100, 100], 1, true, true, 700),
        // Too low a level, and no bar: the same refusal and nothing more.
        ([100, 100], 40, true, false, 50),
        ([100, 100], 1, false, false, 50),
        // A full pack stops it with the same word.
        ([100, 100], 1, true, false, 1800),
    ];
    for (chance, level, bar, fish, ticks) in cases {
        let rust = gather_run(false, chance, level, bar, fish, ticks);
        let script = gather_run(true, chance, level, bar, fish, ticks);
        assert_eq!(
            script, rust,
            "chance {chance:?} level {level} bar {bar} fish {fish}"
        );
    }
    // And the runs are not empty ones.
    let run = gather_run(true, [100, 100], 1, true, false, 1800);
    assert!(run.contains("0: You start salvaging."), "{run}");
    assert!(run.contains("You salvage some scrap steel."), "{run}");
    assert!(run.contains("Your inventory is full."), "{run}");
    let run = gather_run(true, [100, 100], 1, true, true, 100);
    assert!(run.contains("You catch a scrap steel."), "{run}");
    let run = gather_run(true, [100, 100], 40, true, false, 50);
    assert!(run.contains("level of 40 to do that."), "{run}");
    let run = gather_run(true, [100, 100], 1, false, false, 50);
    assert!(run.contains("You need a pry bar."), "{run}");
}

// -- What ends a script's work: everything that ended the Rust turn clock.

/// A player salvaging (or fishing) on the shipped script, one scrap a turn.
fn busy(fish: bool) -> (TestWorld, ConnId) {
    let (mut w, c) = world_of(None, [100, 100], 1, true);
    w.world.set_scripts(shipped_gather());
    if fish {
        w.send(
            c,
            ClientMessage::InteractNpc {
                entity: SPOT,
                option: 0,
                run: false,
            },
        );
    } else {
        salvage(&mut w, c);
    }
    w.step(30);
    assert!(
        held(&w, c, "item.scrap_steel") >= 1,
        "at work to begin with"
    );
    (w, c)
}

/// No run is left, nothing more is got, and the player is no longer shown working.
fn assert_stopped(w: &mut TestWorld, c: ConnId) {
    let had = held(w, c, "item.scrap_steel");
    w.step(200);
    assert_eq!(
        held(w, c, "item.scrap_steel"),
        had,
        "got more after stopping"
    );
    assert!(w.world.runs.is_empty());
}

#[test]
fn a_teleport_ends_the_work() {
    let (mut w, c) = busy(false);
    let id = w.world.player_for(c).unwrap();
    let mut out = Vec::new();
    assert!(w.world.move_player(id, t(10, 10), &mut out));
    assert_stopped(&mut w, c);
}

#[test]
fn a_knock_out_ends_the_work() {
    let (mut w, c) = busy(false);
    let id = w.world.player_for(c).unwrap();
    w.world.knock_out(id);
    assert_stopped(&mut w, c);
}

#[test]
fn a_spot_that_moves_on_ends_the_fishing_and_says_so() {
    let (mut w, c) = busy(true);
    let mut out = Vec::new();
    w.world.left_behind(SPOT, t(20, 20), true, &mut out);
    assert_eq!(texts(&out, c), ["The fish have moved on."]);
    assert_stopped(&mut w, c);
}

#[test]
fn being_hit_does_not_pull_someone_at_work_into_a_fight() {
    let (mut w, c) = busy(false);
    let id = w.world.player_for(c).unwrap();
    w.world.provoke(SPOT, id.0);
    assert_eq!(w.world.players[&id].creature.target, None);
    assert_eq!(w.world.runs.len(), 1);
}
