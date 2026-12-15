//! `::jump`: a jump announced a few ticks ahead and then made, the way a clinic return or a metro will be. The server
//! decides when you move; `::tele` is the same move with no notice.

use super::demo::open_map;
use super::player::ConnId;
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::constants::TICKS_PER_BEAT;
use shared::protocol::{ClientMessage, ServerMessage};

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

/// The `Departing { to, ticks }` messages `c` was sent.
fn departing(out: &[Outbound], c: ConnId) -> Vec<(TileCoord, u32)> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match o.msg {
            ServerMessage::Departing { to, ticks } => Some((to, ticks)),
            _ => None,
        })
        .collect()
}

fn teleported(out: &[Outbound], c: ConnId) -> Vec<TileCoord> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match o.msg {
            ServerMessage::Teleported { at } => Some(at),
            _ => None,
        })
        .collect()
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

#[test]
fn the_jump_is_announced_and_lands_on_the_tick_it_was_told() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    let start = w.pos(c);
    let out = say(&mut w, c, "::jump 20 15 in=5");
    assert_eq!(departing(&out, c), [(t(20, 15), 5)]);
    assert_eq!(teleported(&out, c), [], "not yet");
    assert_eq!(w.pos(c), start);
    let out = w.step(4);
    assert_eq!(teleported(&out, c), [], "four ticks on, one still to wait");
    assert_eq!(w.pos(c), start);
    let out = w.step(1);
    assert_eq!(teleported(&out, c), [t(20, 15)]);
    assert_eq!(w.pos(c), t(20, 15));
    assert_eq!(departing(&out, c), [], "landing is not announced again");
    assert_eq!(teleported(&w.beats(2), c), [], "once");
}

#[test]
fn the_notice_is_a_beat_unless_told_otherwise() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::jump 20 15");
    assert_eq!(
        departing(&out, c),
        [(t(20, 15), u32::try_from(TICKS_PER_BEAT).unwrap())]
    );
}

#[test]
fn walking_calls_it_off() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    say(&mut w, c, "::jump 20 15 in=6");
    w.walk(c, 30, 32, false);
    let out = w.step(1);
    let told = departing(&out, c);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].1, 0, "a notice of zero ticks calls it off");
    let out = w.beats(3);
    assert_eq!(teleported(&out, c), []);
    assert_ne!(w.pos(c), t(20, 15));
}

#[test]
fn a_second_jump_replaces_the_first() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    let first = say(&mut w, c, "::jump 20 15 in=5");
    let second = say(&mut w, c, "::jump 25 10 in=8");
    assert_eq!(departing(&first, c), [(t(20, 15), 5)]);
    assert_eq!(departing(&second, c), [(t(25, 10), 8)]);
    let out = w.step(5);
    assert_eq!(teleported(&out, c), [], "the first is forgotten");
    let out = w.step(3);
    assert_eq!(teleported(&out, c), [t(25, 10)]);
}

#[test]
fn a_blocked_tile_is_refused_with_no_notice() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::jump 40 40");
    assert_eq!(departing(&out, c), []);
    assert_eq!(texts(&out, c), ["You cannot stand there."]);
}

#[test]
fn a_notice_of_no_ticks_or_a_muddle_gets_the_usage() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    for text in [
        "::jump 20 15 in=0",
        "::jump in=0 20 15",
        "::jump 20 15 in=soon",
        "::jump",
    ] {
        let out = say(&mut w, c, text);
        assert_eq!(departing(&out, c), [], "{text}");
        assert_eq!(texts(&out, c).len(), 1, "{text}");
        assert!(texts(&out, c)[0].starts_with("Usage: ::jump"), "{text}");
    }
}

#[test]
fn leaving_drops_the_jump() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    say(&mut w, c, "::jump 20 15 in=2");
    w.leave(c);
    let out = w.beats(2);
    assert_eq!(teleported(&out, c), []);
}

#[test]
fn it_is_a_dev_command() {
    let mut w = world(false);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::jump 20 15");
    assert_eq!(departing(&out, c), []);
    assert_eq!(texts(&out, c), ["Commands are not available here."]);
}
