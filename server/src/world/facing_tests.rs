//! Whoever acts on something, and whoever is acted on, turns to face the other, and onlookers are told.

use super::demo::open_map;
use super::player::ConnId;
use super::scene::{NpcLife, Scene, SceneNpc, SceneObject};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;

const MARA: u32 = 1;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn mara_at(x: i32, y: i32) -> Scene {
    Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Mara".into(),
            pos: t(x, y),
            size: 1,
            options: vec!["Talk to".into()],
            life: NpcLife::default(),
        }],
        ..Scene::default()
    }
}

fn talk(run: bool) -> ClientMessage {
    ClientMessage::InteractNpc {
        entity: MARA,
        option: 0,
        run,
    }
}

/// Every `Facing` that `conn` got, as (who turns, towards which tile).
fn facings(out: &[Outbound], conn: ConnId) -> Vec<(u32, TileCoord)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::Facing { entity, at } => Some((entity, at)),
            _ => None,
        })
        .collect()
}

fn me(w: &TestWorld, c: ConnId) -> u32 {
    w.world.player_for(c).unwrap().0
}

#[test]
fn talking_turns_you_to_them_and_them_to_you() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(33, 32));
    let c = w.join();
    w.beats(1);
    w.send(c, talk(false));
    let out = w.beat();
    let mut got = facings(&out, c);
    got.sort();
    assert_eq!(got, [(MARA, t(32, 32)), (me(&w, c), t(33, 32))]);
    assert_eq!(facings(&w.beats(4), c), [], "once, not every tick");
}

#[test]
fn walking_over_turns_you_when_you_arrive_not_before() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(36, 32));
    let c = w.join();
    w.beats(1);
    w.send(c, talk(false));
    assert_eq!(facings(&w.beats(3), c), []);
    let got = facings(&w.beat(), c);
    assert!(got.contains(&(me(&w, c), t(36, 32))), "{got:?}");
}

#[test]
fn onlookers_are_told_and_those_out_of_view_are_not() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(33, 32));
    let actor = w.join();
    let near = w.join_as("Near", t(32, 33));
    let far = w.join_as("Far", t(32, 90));
    w.beats(1);
    w.send(actor, talk(false));
    let out = w.beat();
    let mut seen = facings(&out, near);
    seen.sort();
    assert_eq!(seen, [(MARA, t(32, 32)), (me(&w, actor), t(33, 32))]);
    assert_eq!(facings(&out, far), []);
}

#[test]
fn a_target_that_cannot_be_reached_turns_nobody() {
    let mut map = open_map();
    for (x, y) in [(35, 32), (37, 32), (36, 31), (36, 33)] {
        map.add(t(x, y), CollisionFlags::BLOCKED);
    }
    let mut w = TestWorld::with_scene(WorldConfig::default(), map, mara_at(36, 32));
    let c = w.join();
    w.beats(1);
    w.send(c, talk(false));
    assert_eq!(facings(&w.beats(10), c), []);
}

#[test]
fn a_big_object_is_faced_at_its_nearest_tile() {
    let mut map = open_map();
    for (x, y) in [(36, 32), (37, 32), (36, 33), (37, 33)] {
        map.add(t(x, y), CollisionFlags::BLOCKED);
    }
    let heap = SceneObject {
        when: None,
        also: Vec::new(),
        work: None,
        footprint: Footprint {
            x: 36,
            y: 32,
            width: 2,
            length: 2,
            plane: 0,
        },
        rot: 0,
        standable: false,
        options: vec!["Salvage".into()],
    };
    let scene = Scene {
        objects: [((3, 36, 32, 0), heap)].into(),
        ..Scene::default()
    };
    let mut w = TestWorld::with_scene(WorldConfig::default(), map, scene);
    let c = w.join();
    w.beats(1);
    w.send(
        c,
        ClientMessage::InteractObject {
            object: 3,
            x: 36,
            y: 32,
            option: 0,
            run: false,
        },
    );
    let got = facings(&w.beats(5), c);
    assert_eq!(got, [(me(&w, c), t(36, 32))]);
}
