use super::player::ConnId;
use super::*;
use crate::harness::TestWorld;
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, ServerMessage};

const SLOW_DOWN: &str = "You're talking too fast. That was not sent.";

fn say(w: &mut TestWorld, conn: ConnId, text: &str) {
    w.send(conn, ClientMessage::Say { text: text.into() });
}

/// What `conn` heard in these messages: (speaker, name, text).
fn heard(out: &[Outbound], conn: ConnId) -> Vec<(u32, String, String)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Chat {
                speaker,
                name,
                text,
            } => Some((*speaker, name.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

fn line(speaker: u32, name: &str, text: &str) -> (u32, String, String) {
    (speaker, name.into(), text.into())
}

#[test]
fn the_speaker_and_those_in_view_hear_it() {
    let mut w = TestWorld::new();
    let nico = w.join_as("Nico", TileCoord::new(32, 32, 0));
    let near = w.join_as("Near", TileCoord::new(35, 32, 0));
    let far = w.join_as("Far", TileCoord::new(60, 32, 0));
    w.step(1);
    say(&mut w, nico, "  anyone selling scrap?  ");
    let out = w.step(1);
    let wanted = vec![line(1, "Nico", "anyone selling scrap?")];
    assert_eq!(heard(&out, nico), wanted);
    assert_eq!(heard(&out, near), wanted);
    assert_eq!(heard(&out, far), vec![]);
}

#[test]
fn a_newcomer_is_announced_before_what_they_say() {
    let mut w = TestWorld::new();
    let nico = w.join_as("Nico", TileCoord::new(32, 32, 0));
    w.step(1);
    let late = w.join_as("Late", TileCoord::new(33, 32, 0));
    say(&mut w, late, "hello");
    let out = w.step(1);
    let mine: Vec<&ServerMessage> = out
        .iter()
        .filter(|o| o.conn == nico)
        .map(|o| &o.msg)
        .collect();
    let seen = mine
        .iter()
        .position(|m| matches!(m, ServerMessage::Visibility { .. }));
    let said = mine
        .iter()
        .position(|m| matches!(m, ServerMessage::Chat { .. }));
    assert!(seen.is_some() && said > seen, "{mine:?}");
}

#[test]
fn messages_must_be_two_ticks_apart() {
    let mut w = TestWorld::new();
    let c = w.join_as("Nico", TileCoord::new(32, 32, 0));
    w.step(1);
    say(&mut w, c, "one");
    assert_eq!(heard(&w.step(1), c), vec![line(1, "Nico", "one")]);
    say(&mut w, c, "two");
    let out = w.step(1);
    assert_eq!(heard(&out, c), vec![]);
    let refused = ServerMessage::GameMessage {
        text: SLOW_DOWN.into(),
        speaker: None,
    };
    assert!(out.contains(&Outbound {
        conn: c,
        msg: refused
    }));
    say(&mut w, c, "three");
    assert_eq!(heard(&w.step(1), c), vec![line(1, "Nico", "three")]);
}

#[test]
fn two_in_one_tick_deliver_only_the_first() {
    let mut w = TestWorld::new();
    let c = w.join_as("Nico", TileCoord::new(32, 32, 0));
    w.step(1);
    say(&mut w, c, "one");
    say(&mut w, c, "two");
    assert_eq!(heard(&w.step(1), c), vec![line(1, "Nico", "one")]);
}

#[test]
fn blank_and_overlong_messages_send_nothing() {
    let mut w = TestWorld::new();
    let c = w.join_as("Nico", TileCoord::new(32, 32, 0));
    w.step(1);
    for text in ["   ".to_string(), "a".repeat(301)] {
        say(&mut w, c, &text);
        let out = w.step(1);
        assert_eq!(heard(&out, c), vec![]);
        assert!(
            !out.iter()
                .any(|o| matches!(o.msg, ServerMessage::GameMessage { .. }))
        );
    }
    // Neither of them used up the turn.
    say(&mut w, c, "ok");
    assert_eq!(heard(&w.step(1), c), vec![line(1, "Nico", "ok")]);
}

#[test]
fn talking_does_not_stop_a_walk() {
    let mut w = TestWorld::new();
    let c = w.join_as("Nico", TileCoord::new(32, 32, 0));
    w.step(1);
    w.walk(c, 35, 32, false);
    w.beats(1);
    say(&mut w, c, "on my way");
    w.beats(3);
    assert_eq!(w.pos(c), TileCoord::new(35, 32, 0));
}
