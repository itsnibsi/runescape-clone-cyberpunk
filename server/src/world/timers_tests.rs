//! NPC timers and moving spots, on a small strip of water with the shipped content's ids.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, Movement, NpcLife, Scene, SceneNpc, WorkSpot};
use super::work_fixture::{id_of, shipped_and};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};

/// `item.raw_eel`.
const FISH: u32 = 18;
const SPOT: u32 = 1;
const MOVED: &str = "The fish have moved on.";
const BEAT: u32 = TICKS_PER_BEAT as u32;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn content() -> Content {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    Content::load(&root).unwrap()
}

fn host(code: &str) -> ScriptHost {
    let source = ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    };
    ScriptHost::load(&[source], &content()).unwrap()
}

/// A script that runs `body` every `low` to `high` beats.
fn every(low: u32, high: u32, body: &str) -> String {
    format!(
        "on_npc_timer(\"npc.fishing_spot\", \"move\", {{ {low}, {high} }}, function()\n{body}\nend)"
    )
}

/// A spot at `home` that can also be at each of `places`.
fn spot(home: TileCoord, places: &[TileCoord]) -> SceneNpc {
    SceneNpc {
        when: None,
        npc: content().ids.id("npc.fishing_spot").unwrap(),
        name: "Fishing spot".into(),
        pos: home,
        size: 1,
        options: vec!["Fish".into()],
        life: NpcLife {
            movement: Movement::Places(places.to_vec()),
            work: Some(WorkSpot {
                options: vec!["Fish".into()],
                moved: Some(MOVED.into()),
            }),
            ..NpcLife::default()
        },
    }
}

/// `spots` in a north-south channel of water at x = 31, running `code`.
fn world_with(spots: Vec<SceneNpc>, code: &str) -> TestWorld {
    let item = ItemInfo {
        name: "raw_eel".into(),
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
    let scene = Scene {
        items: [(FISH, item)].into(),
        npcs: spots,
        ..Scene::default()
    };
    let mut map = open_map();
    for y in 30..=60 {
        map.add(t(31, y), CollisionFlags::BLOCKED | CollisionFlags::WATER);
    }
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    assert_eq!(id_of("item.raw_eel"), FISH);
    let gather = "gather = { stat = \"stat.fishing\", level = 1, xp = 1, item = \"item.raw_eel\", \
                  chance = [100, 100] }";
    w.world
        .set_scripts(shipped_and(&[("npc.fishing_spot", gather.into())], code));
    w
}

/// One spot at (31, 32) that can also be at (31, 36).
fn world(code: &str) -> TestWorld {
    world_with(vec![spot(t(31, 32), &[t(31, 36)])], code)
}

fn at(w: &TestWorld, entity: u32) -> TileCoord {
    w.world.npc_pos(entity).unwrap()
}

fn fish(w: &mut TestWorld, conn: ConnId) {
    let msg = ClientMessage::InteractNpc {
        entity: SPOT,
        option: 0,
        run: false,
    };
    w.send(conn, msg);
}

fn texts(out: &[Outbound], conn: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Where `conn` was told the spot appeared, and whether it was told it left.
fn seen(out: &[Outbound], conn: ConnId) -> (Vec<TileCoord>, bool) {
    let mut appeared = Vec::new();
    let mut left = false;
    for o in out.iter().filter(|o| o.conn == conn) {
        if let ServerMessage::Visibility {
            entered, left: ids, ..
        } = &o.msg
        {
            appeared.extend(entered.iter().filter(|e| e.id == SPOT).map(|e| e.position));
            left |= ids.contains(&SPOT);
        }
    }
    (appeared, left)
}

#[test]
fn a_timer_fires_on_exactly_its_tick_and_again_after() {
    let mut w = world(&every(2, 2, "relocate()"));
    w.step(2 * BEAT - 1);
    assert_eq!(at(&w, SPOT), t(31, 32));
    w.step(1);
    assert_eq!(at(&w, SPOT), t(31, 36));
    w.step(2 * BEAT - 1);
    assert_eq!(at(&w, SPOT), t(31, 36));
    w.step(1);
    assert_eq!(at(&w, SPOT), t(31, 32));
}

#[test]
fn the_same_seed_gives_the_same_moves() {
    let play = || {
        let places = [t(31, 34), t(31, 36), t(31, 38)];
        let mut w = world_with(vec![spot(t(31, 32), &places)], &every(1, 5, "relocate()"));
        let mut visited = Vec::new();
        for _ in 0..40 {
            w.step(BEAT);
            visited.push(at(&w, SPOT));
        }
        (visited, w.digest())
    };
    let (first, second) = (play(), play());
    assert_eq!(first, second);
    let mut places = first.0;
    places.dedup();
    assert!(places.len() > 3, "it gets about: {places:?}");
}

#[test]
fn the_digest_covers_time_left_on_a_timer() {
    let mut a = world(&every(50, 50, "relocate()"));
    let mut b = world(&every(60, 60, "relocate()"));
    a.step(1);
    b.step(1);
    assert_ne!(a.digest(), b.digest());
}

#[test]
fn whoever_was_fishing_stops_and_is_told_once() {
    let mut w = world(&every(20, 20, "relocate()"));
    let c = w.join_as("Ada", t(32, 32));
    w.step(1);
    fish(&mut w, c);
    let before = w.step(20 * BEAT - 3);
    assert!(!texts(&before, c).contains(&MOVED.to_string()));
    let out = w.step(10 * BEAT);
    assert_eq!(
        texts(&out, c).iter().filter(|s| *s == MOVED).count(),
        1,
        "{:?}",
        texts(&out, c)
    );
    let stopped = out
        .iter()
        .any(|o| o.conn == c && matches!(o.msg, ServerMessage::Working { at: None, .. }));
    assert!(stopped);
    let caught = w.world.inventory(w.world.player_for(c).unwrap()).len();
    w.step(8 * BEAT);
    let after = w.world.inventory(w.world.player_for(c).unwrap()).len();
    assert_eq!(caught, after, "no more fish from where it was");
}

#[test]
fn someone_on_the_way_follows_it() {
    let mut w = world(&every(6, 6, "relocate()"));
    let c = w.join_as("Ada", t(40, 32));
    w.step(1);
    fish(&mut w, c);
    let out = w.step(11 * BEAT + 3);
    assert_eq!(at(&w, SPOT), t(31, 36), "moved once by now");
    assert!(texts(&out, c).iter().any(|s| s == "You start fishing."));
    assert_eq!(w.pos(c), t(32, 36));
}

#[test]
fn someone_on_the_way_gives_up_if_it_goes_out_of_sight() {
    let spots = vec![spot(t(31, 32), &[t(31, 60)])];
    let mut w = world_with(spots, &every(3, 3, "relocate()"));
    let c = w.join_as("Ada", t(40, 32));
    w.step(1);
    fish(&mut w, c);
    let out = w.step(14 * BEAT);
    assert!(!texts(&out, c).iter().any(|s| s == "You start fishing."));
    assert!(w.pos(c).y < 40, "not walked after it: {:?}", w.pos(c));
}

#[test]
fn an_onlooker_sees_it_leave_and_then_appear_without_sliding() {
    let mut w = world(&every(2, 2, "relocate()"));
    let c = w.join_as("Ada", t(35, 32));
    w.step(2 * BEAT - 1);
    let moved = w.step(1);
    assert_eq!(seen(&moved, c), (vec![], true));
    let next = w.step(1);
    assert_eq!(seen(&next, c), (vec![t(31, 36)], false));
}

#[test]
fn a_spot_never_takes_an_occupied_place() {
    let spots = vec![
        spot(t(31, 32), &[t(31, 34), t(31, 36)]),
        spot(t(31, 34), &[]),
    ];
    let mut w = world_with(spots, &every(1, 1, "relocate()"));
    for _ in 0..12 {
        w.step(BEAT);
        assert_ne!(at(&w, SPOT), at(&w, 2));
    }
}

#[test]
fn with_nowhere_free_it_stays_and_the_script_is_told() {
    let spots = vec![spot(t(31, 32), &[t(31, 34)]), spot(t(31, 34), &[])];
    let code = every(1, 1, "if relocate() then error(\"moved\") end");
    let mut w = world_with(spots, &code);
    let c = w.join_as("Ada", t(35, 32));
    w.step(1);
    let out = w.step(3 * BEAT);
    assert_eq!(at(&w, SPOT), t(31, 32));
    assert_eq!(seen(&out, c), (vec![], false));
}

#[test]
fn a_failed_run_costs_only_that_run() {
    for first in ["say(\"hello\")", "while true do end", "error(\"no\")"] {
        let code = format!(
            "local runs = 0\n{}",
            every(
                1,
                1,
                &format!("runs += 1\nif runs == 1 then {first} end\nrelocate()")
            )
        );
        let mut w = world(&code);
        w.step(BEAT);
        assert_eq!(at(&w, SPOT), t(31, 32), "{first}");
        w.step(BEAT);
        assert_eq!(at(&w, SPOT), t(31, 36), "{first}");
    }
}

#[test]
fn timers_of_different_paces_run_side_by_side() {
    let code = "on_npc_timer(\"npc.fishing_spot\", \"quick\", { 2, 2 }, function() relocate() end)\n\
                on_npc_timer(\"npc.fishing_spot\", \"slow\", { 3, 3 }, function() relocate() end)";
    let mut w = world(code);
    let mut moved = Vec::new();
    let mut last = at(&w, SPOT);
    for beat in 1..=6 {
        w.step(BEAT);
        // At beat 6 both are due and it goes there and back.
        if at(&w, SPOT) != last {
            moved.push(beat);
            last = at(&w, SPOT);
        }
    }
    assert_eq!(moved, [2, 3, 4]);
}

#[test]
fn a_reload_keeps_the_time_left_and_runs_the_new_handler() {
    let mut w = world(&every(4, 4, "error(\"old\")"));
    w.step(2 * BEAT);
    w.world.set_scripts(host(&every(4, 4, "relocate()")));
    w.step(2 * BEAT - 1);
    assert_eq!(at(&w, SPOT), t(31, 32));
    w.step(1);
    assert_eq!(at(&w, SPOT), t(31, 36));
}

#[test]
fn a_reload_with_a_shorter_interval_does_not_wait_out_the_old_one() {
    let mut w = world(&every(100, 100, "relocate()"));
    w.step(BEAT);
    w.world.set_scripts(host(&every(2, 2, "relocate()")));
    w.step(2 * BEAT);
    assert_eq!(at(&w, SPOT), t(31, 36));
}

#[test]
fn a_reload_without_the_timer_stops_it() {
    let mut w = world(&every(2, 2, "relocate()"));
    w.world.set_scripts(host(""));
    w.step(10 * BEAT);
    assert_eq!(at(&w, SPOT), t(31, 32));
}
