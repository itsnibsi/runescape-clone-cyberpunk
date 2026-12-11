//! `::spawn`: creatures made to order on a dev server.

use super::combat_tests::{dog, scene};
use super::demo::open_map;
use super::player::ConnId;
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, EntityKind, ServerMessage};

fn world(dev: bool) -> (TestWorld, ConnId) {
    let mut s = scene(dog());
    // The one that is there from the start is also what can be made.
    s.bestiary.insert("dog".into(), s.npcs[0].clone());
    s.npcs.clear();
    let cfg = WorldConfig {
        dev,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), s);
    let c = w.join();
    w.step(1);
    (w, c)
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<Outbound> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(1)
}

/// Entity ids and tiles of the NPCs that came into view.
fn appeared(out: &[Outbound]) -> Vec<(u32, TileCoord)> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { entered, .. } => Some(entered),
            _ => None,
        })
        .flatten()
        .filter(|e| matches!(e.kind, EntityKind::Npc { .. }))
        .map(|e| (e.id, e.position))
        .collect()
}

fn told(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn spawned_creatures_stand_on_free_tiles_beside_you() {
    let (mut w, c) = world(true);
    let here = w.pos(c);
    let made = appeared(&say(&mut w, c, "::spawn dog 3"));
    assert_eq!(made.len(), 3);
    let mut tiles: Vec<_> = made.iter().map(|m| (m.1.x, m.1.y)).collect();
    tiles.sort_unstable();
    tiles.dedup();
    assert_eq!(tiles.len(), 3, "one to a tile");
    for (_, at) in made {
        assert_ne!(at, here);
        assert!(super::interest::chebyshev(at, here) <= 2);
    }
}

#[test]
fn no_more_than_ten_at_a_time() {
    let (mut w, c) = world(true);
    assert_eq!(appeared(&say(&mut w, c, "::spawn dog 50")).len(), 10);
}

#[test]
fn a_spawned_creature_does_not_come_back() {
    let (mut w, c) = world(true);
    let id = appeared(&say(&mut w, c, "::spawn dog"))[0].0;
    let me = w.world.player_for(c).unwrap().0;
    w.world.fell(me, id);
    w.beats(40);
    assert_eq!(w.world.npc_pos(id), None);
}

#[test]
fn clear_removes_what_was_spawned() {
    let (mut w, c) = world(true);
    let id = appeared(&say(&mut w, c, "::spawn dog"))[0].0;
    let out = say(&mut w, c, "::spawn clear");
    assert_eq!(w.world.npc_pos(id), None);
    assert!(out.iter().any(|o| matches!(
        &o.msg,
        ServerMessage::Visibility { left, .. } if left.contains(&id)
    )));
}

#[test]
fn blocked_tiles_are_passed_over() {
    let mut s = scene(dog());
    s.bestiary.insert("dog".into(), s.npcs[0].clone());
    s.npcs.clear();
    let mut map = open_map();
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let here = cfg.spawn;
    map.add(
        TileCoord::new(here.x + 1, here.y, here.plane),
        CollisionFlags::BLOCKED,
    );
    let mut w = TestWorld::with_scene(cfg, map, s);
    let c = w.join();
    w.step(1);
    for (_, at) in appeared(&say(&mut w, c, "::spawn dog 8")) {
        assert_ne!((at.x, at.y), (here.x + 1, here.y));
    }
}

#[test]
fn unknown_names_and_bad_counts_are_refused() {
    let (mut w, c) = world(true);
    for text in ["::spawn", "::spawn cat", "::spawn dog 0", "::spawn dog x"] {
        let out = say(&mut w, c, text);
        assert!(appeared(&out).is_empty(), "{text}");
        assert!(!told(&out).is_empty(), "{text}");
    }
}

#[test]
fn only_a_dev_server_spawns() {
    let (mut w, c) = world(false);
    assert!(appeared(&say(&mut w, c, "::spawn dog")).is_empty());
}
