//! A new character's way into the world: aboard a cart at the far west end of the track, carried to the platform by the
//! spawn and let out there. On a hand-built line, then once on the shipped map.

use super::player::ConnId;
use super::scene::{LineStop, Scene};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionMap;
use shared::protocol::{ClientMessage, ServerMessage};

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

const WEST: i32 = 5;
const STATION: i32 = 40;
const RAIL_Y: i32 = 24;

fn world() -> TestWorld {
    let mut map = CollisionMap::new();
    map.load_square(0, 0, 0);
    let mut scene = Scene::default();
    for x in WEST..=60 {
        scene.rails.insert((x, RAIL_Y, 0));
    }
    scene.stops.push(LineStop {
        object: 1,
        board: (STATION, RAIL_Y - 2, 0),
        rail: (STATION, RAIL_Y, 0),
        name: 0,
    });
    scene.stop_names.push("Here".into());
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: t(STATION, 10),
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, map, scene)
}

fn riding(w: &TestWorld, c: ConnId) -> bool {
    w.world.is_riding(w.world.player_for(c).unwrap())
}

#[test]
fn a_new_character_starts_aboard_at_the_end_of_the_track() {
    let mut w = world();
    let c = w.join_arriving();
    let out = w.step(1);
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::Welcome { position, .. } if position == t(WEST, RAIL_Y)
    )));
    assert!(riding(&w, c));
    assert!(out.iter().any(|o| matches!(
        &o.msg,
        ServerMessage::CartStarted { at, ahead, to, .. }
            if *at == t(WEST, RAIL_Y) && *ahead == t(WEST + 1, RAIL_Y) && to == "Here"
    )));
    assert!(
        !out.iter()
            .any(|o| matches!(o.msg, ServerMessage::RideStarted { .. })),
        "a cart, not a tram"
    );
}

#[test]
fn the_cart_takes_its_time_and_lets_them_out_on_the_platform() {
    let mut w = world();
    let c = w.join_arriving();
    w.step(100);
    let part_way = w.pos(c);
    assert!(
        part_way.x > WEST && part_way.x < STATION - 5,
        "{part_way:?}"
    );
    assert_eq!(part_way.y, RAIL_Y);
    w.step(300);
    assert!(!riding(&w, c));
    assert_eq!(w.pos(c), t(STATION, RAIL_Y - 1));
}

#[test]
fn anyone_else_starts_where_they_were() {
    let mut w = world();
    let c = w.join_as("Old Hand", t(20, 10));
    w.step(5);
    assert!(!riding(&w, c));
    assert_eq!(w.pos(c), t(20, 10));
}

#[test]
fn nobody_wanders_off_on_the_way_in() {
    let mut w = world();
    let c = w.join_arriving();
    w.step(60);
    w.send(
        c,
        ClientMessage::WalkTo {
            x: 10,
            y: 10,
            run: false,
        },
    );
    w.step(20);
    assert_eq!(w.pos(c).y, RAIL_Y);
    assert!(riding(&w, c));
}

#[test]
fn leaving_on_the_way_in_is_saved_as_having_arrived() {
    let mut w = world();
    let c = w.join_arriving();
    w.step(60);
    w.leave(c);
    w.step(1);
    let saves = w.world.drain_saves();
    assert_eq!(
        saves.last().unwrap().snapshot.position,
        t(STATION, RAIL_Y - 1)
    );
}

#[test]
fn the_dev_command_plays_it_again() {
    let mut w = world();
    let c = w.join();
    w.step(2);
    w.send(
        c,
        ClientMessage::Say {
            text: "::arrive".into(),
        },
    );
    w.step(3);
    assert!(riding(&w, c));
    assert_eq!(w.pos(c), t(WEST, RAIL_Y));
    w.step(400);
    assert!(!riding(&w, c));
    assert_eq!(w.pos(c), t(STATION, RAIL_Y - 1));
}

#[test]
fn on_the_shipped_map_the_cart_comes_from_the_west_and_leaves_them_in_town() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = shared::content::Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    let spawn = map.spawn;
    let scene = Scene::new(&content, &map);
    let cfg = WorldConfig {
        spawn,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    let c = w.join_arriving();
    w.step(1);
    let from = w.pos(c);
    assert!(from.x < spawn.x - 40, "{from:?}");
    w.step(900);
    assert!(!riding(&w, c));
    let off = w.pos(c);
    assert!(
        (off.x - spawn.x).abs() < 30 && (off.y - spawn.y).abs() < 30,
        "{off:?}"
    );
}
