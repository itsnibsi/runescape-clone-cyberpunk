//! `::tele <x> <y>` on a dev server: stand anywhere without walking there.

use super::demo::open_map;
use super::player::ConnId;
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, EntityKind, ServerMessage};

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn world(dev: bool) -> TestWorld {
    let mut map = open_map();
    map.add(t(40, 40), CollisionFlags::BLOCKED);
    let cfg = WorldConfig {
        dev,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_map(cfg, map)
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<Outbound> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(1)
}

fn texts(out: &[Outbound], c: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The `Teleported` tiles `c` was sent.
fn teleported(out: &[Outbound], c: ConnId) -> Vec<TileCoord> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match o.msg {
            ServerMessage::Teleported { at } => Some(at),
            _ => None,
        })
        .collect()
}

#[test]
fn a_dev_server_moves_you_there_and_tells_you() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::tele 20 15");
    assert_eq!(w.pos(c), t(20, 15));
    assert_eq!(teleported(&out, c), [t(20, 15)]);
    assert_eq!(
        texts(&out, c),
        Vec::<String>::new(),
        "no chatter on success"
    );
    assert_eq!(teleported(&w.beats(2), c), [], "once");
}

#[test]
fn it_ends_a_walk_and_whatever_was_under_way() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    w.walk(c, 50, 32, false);
    w.beats(1);
    say(&mut w, c, "::tele 10 10");
    w.beats(3);
    assert_eq!(w.pos(c), t(10, 10), "the old walk does not carry on");
}

#[test]
fn onlookers_see_you_go_and_come_back_at_the_new_tile() {
    let mut w = world(true);
    let a = w.join();
    let b = w.join_as("Bee", t(34, 32));
    w.step(1);
    let me = w.world.player_for(a).unwrap().0;
    let out = say(&mut w, a, "::tele 36 32");
    let left: Vec<u32> = out
        .iter()
        .filter(|o| o.conn == b)
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { left, .. } => Some(left.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(left, [me], "gone for a tick, not seen to run there");
    let again = w.step(1);
    let entered: Vec<_> = again
        .iter()
        .filter(|o| o.conn == b)
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { entered, .. } => Some(entered.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(entered.len(), 1);
    assert_eq!(entered[0].position, t(36, 32));
    assert!(matches!(entered[0].kind, EntityKind::Player { .. }));
}

#[test]
fn nonsense_and_blocked_tiles_are_refused_and_nothing_moves() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    for bad in ["::tele", "::tele 5", "::tele a b", "::tele 5 5 5"] {
        let out = say(&mut w, c, bad);
        assert_eq!(texts(&out, c), ["Usage: ::tele <x> <y>"], "{bad}");
    }
    for blocked in ["::tele 40 40", "::tele 5000 5000"] {
        let out = say(&mut w, c, blocked);
        assert_eq!(texts(&out, c), ["You cannot stand there."], "{blocked}");
    }
    assert_eq!(w.pos(c), t(32, 32));
    assert!(teleported(&w.beats(1), c).is_empty());
}

#[test]
fn an_ordinary_server_does_not_have_it() {
    let mut w = world(false);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::tele 20 15");
    assert_eq!(texts(&out, c), ["Commands are not available here."]);
    assert_eq!(w.pos(c), t(32, 32));
}
