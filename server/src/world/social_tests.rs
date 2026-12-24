use super::player::ConnId;
use super::*;
use crate::harness::TestWorld;
use shared::protocol::Channel;
use shared::social::{INVITE_TICKS, PARTY_MAX, WORLD_GAP_TICKS};

/// Say `text` and return what everyone was told.
fn say(w: &mut TestWorld, who: ConnId, text: &str) -> Vec<Outbound> {
    // Everybody may talk again.
    let mut out = w.step(2);
    w.send(who, ClientMessage::Say { text: text.into() });
    out.extend(w.step(1));
    out
}

fn lines(out: &[Outbound], conn: ConnId) -> Vec<(Channel, String, String)> {
    let theirs = out.iter().filter(|o| o.conn == conn);
    theirs
        .filter_map(|o| match &o.msg {
            ServerMessage::ChannelChat {
                channel,
                name,
                text,
            } => Some((*channel, name.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

fn told(out: &[Outbound], conn: ConnId) -> String {
    let theirs = out.iter().filter(|o| o.conn == conn);
    theirs
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn line(channel: Channel, name: &str, text: &str) -> (Channel, String, String) {
    (channel, name.into(), text.into())
}

/// People far apart, so that nothing is heard by standing near.
fn town(names: &[&str]) -> (TestWorld, Vec<ConnId>) {
    let mut w = TestWorld::new();
    let conns = (0..)
        .zip(names)
        .map(|(i, name)| w.join_as(name, TileCoord::new(i * 50, 32, 0)))
        .collect();
    w.step(1);
    (w, conns)
}

fn party(w: &mut TestWorld, leader: ConnId, others: &[(ConnId, &str)]) {
    for &(conn, name) in others {
        say(w, leader, &format!("/invite {name}"));
        let out = say(w, conn, "/accept");
        assert!(told(&out, leader).contains("has joined"), "{name}");
    }
}

#[test]
fn a_whisper_finds_the_longest_name_and_can_be_answered() {
    let (mut w, c) = town(&["Mara", "Mara Voss", "Nico"]);
    let out = say(&mut w, c[2], "/w mara voss <b>meet</b> me");
    assert_eq!(lines(&out, c[0]), []);
    assert_eq!(
        lines(&out, c[1]),
        [line(Channel::WhisperFrom, "Nico", "meet me")]
    );
    assert_eq!(
        lines(&out, c[2]),
        [line(Channel::WhisperTo, "Mara Voss", "meet me")]
    );
    let out = say(&mut w, c[1], "/r where?");
    assert_eq!(
        lines(&out, c[2]),
        [line(Channel::WhisperFrom, "Mara Voss", "where?")]
    );
    assert!(told(&say(&mut w, c[0], "/r hm"), c[0]).contains("nobody to answer"));
    assert!(told(&say(&mut w, c[0], "/w Bob hi"), c[0]).contains("Nobody of that name"));
    w.leave(c[1]);
    w.step(1);
    let out = say(&mut w, c[2], "/w mara voss hi");
    assert_eq!(
        lines(&out, c[0]),
        [line(Channel::WhisperFrom, "Nico", "voss hi")],
        "with Mara Voss gone, Mara is who the line names"
    );
}

#[test]
fn the_world_channel_reaches_everyone_and_not_too_often() {
    let (mut w, c) = town(&["Mara", "Nico"]);
    let wanted = [line(Channel::World, "Mara", "selling scrap")];
    let out = say(&mut w, c[0], "/world selling scrap");
    assert_eq!(lines(&out, c[0]), wanted);
    assert_eq!(lines(&out, c[1]), wanted);
    let out = say(&mut w, c[0], "/world again");
    assert_eq!(lines(&out, c[1]), []);
    w.step(u32::try_from(WORLD_GAP_TICKS).unwrap());
    assert_eq!(lines(&say(&mut w, c[0], "/world again"), c[1]).len(), 1);
}

#[test]
fn slash_lines_are_never_said_aloud_and_are_paced_like_talk() {
    let mut w = TestWorld::new();
    let a = w.join_as("Mara", TileCoord::new(30, 32, 0));
    let b = w.join_as("Nico", TileCoord::new(31, 32, 0));
    w.step(1);
    let out = say(&mut w, a, "/wisper Nico secret");
    assert!(told(&out, a).contains("/help"));
    assert!(
        !out.iter()
            .any(|o| o.conn == b && matches!(o.msg, ServerMessage::Chat { .. }))
    );
    w.step(2);
    for text in ["/w Nico one", "/w Nico two"] {
        w.send(a, ClientMessage::Say { text: text.into() });
    }
    let out = w.step(1);
    assert_eq!(lines(&out, b).len(), 1);
    assert!(told(&out, a).contains("too fast"));
}

#[test]
fn a_party_talks_and_its_lead_passes_on() {
    let (mut w, c) = town(&["Ada", "Bea", "Cyd", "Dee"]);
    party(&mut w, c[0], &[(c[1], "Bea"), (c[2], "Cyd")]);
    let out = say(&mut w, c[1], "/p this way");
    for &member in &c[..3] {
        assert_eq!(
            lines(&out, member),
            [line(Channel::Party, "Bea", "this way")]
        );
    }
    assert_eq!(lines(&out, c[3]), []);
    let out = say(&mut w, c[1], "/invite Dee");
    assert!(told(&out, c[1]).contains("Only a party's leader"));
    // The leader's connection drops.
    w.leave(c[0]);
    let out = w.step(1);
    assert!(told(&out, c[2]).contains("Ada has left") && told(&out, c[2]).contains("Bea leads"));
    let out = say(&mut w, c[1], "/kick Cyd");
    assert!(told(&out, c[2]).contains("put out"));
    assert!(told(&out, c[1]).contains("The party is over"));
    assert!(told(&say(&mut w, c[1], "/party"), c[1]).contains("not in a party"));
}

#[test]
fn a_party_has_a_limit_even_when_more_were_asked_in_time() {
    let names = ["Ada", "Bea", "Cyd", "Dee", "Eve", "Fay", "Gus"];
    assert_eq!(names.len(), PARTY_MAX + 2);
    let (mut w, c) = town(&names);
    for name in &names[1..] {
        say(&mut w, c[0], &format!("/invite {name}"));
    }
    for &conn in &c[1..PARTY_MAX] {
        assert!(told(&say(&mut w, conn, "/accept"), conn).contains("has joined"));
    }
    let late = c[PARTY_MAX];
    assert!(told(&say(&mut w, late, "/accept"), late).contains("no place"));
}

#[test]
fn an_invitation_lapses_and_one_is_enough_at_a_time() {
    let (mut w, c) = town(&["Ada", "Bea", "Cyd"]);
    say(&mut w, c[0], "/invite Cyd");
    assert!(told(&say(&mut w, c[1], "/invite Cyd"), c[1]).contains("already"));
    w.step(u32::try_from(INVITE_TICKS).unwrap());
    assert!(told(&say(&mut w, c[2], "/accept"), c[2]).contains("Nobody has invited"));
    assert!(told(&say(&mut w, c[1], "/invite Cyd"), c[2]).contains("/accept"));
}

#[test]
fn whoever_is_ignored_is_not_heard_anywhere_and_not_told() {
    let mut w = TestWorld::new();
    let pest = w.join_as("Pest", TileCoord::new(30, 32, 0));
    let mara = w.join_as("Mara", TileCoord::new(31, 32, 0));
    w.step(1);
    assert!(told(&say(&mut w, mara, "/ignore PEST"), mara).contains("no longer hear"));
    for text in ["hello", "/w Mara hello", "/world hello", "/invite Mara"] {
        let out = say(&mut w, pest, text);
        let heard = out.iter().filter(|o| o.conn == mara).any(|o| {
            matches!(
                o.msg,
                ServerMessage::Chat { .. }
                    | ServerMessage::ChannelChat { .. }
                    | ServerMessage::GameMessage { .. }
            )
        });
        assert!(!heard, "{text}");
        assert!(!told(&out, pest).contains("ignor"), "{text}");
    }
    // It is saved with the character.
    let saved = w.world.saves_for_all();
    assert!(saved.iter().any(|s| s.snapshot().ignored == ["pest"]));
    say(&mut w, mara, "/unignore pest");
    let out = say(&mut w, pest, "/w Mara hello");
    assert_eq!(lines(&out, mara).len(), 1);
}

#[test]
fn in_a_crowd_the_nearest_and_the_party_are_seen() {
    let cfg = WorldConfig {
        crowd: Some(20),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, demo::open_map());
    let me = w.join_as("Mara", TileCoord::new(32, 32, 0));
    let friend = w.join_as("Nico", TileCoord::new(62, 32, 0));
    w.step(2);
    party(&mut w, me, &[(friend, "Nico")]);
    let id = |w: &TestWorld, conn| w.world.player_for(conn).expect("online");
    let known = |w: &TestWorld| w.world.players[&id(w, me)].known.clone();
    let crowd: Vec<ConnId> = (0..45)
        .map(|i| w.join_as(&format!("Body {i}"), TileCoord::new(33 + i % 30, 40, 0)))
        .collect();
    let out = w.step(1);
    let seen = known(&w);
    assert!(seen.len() <= 21, "{} seen", seen.len());
    assert!(seen.contains(&id(&w, friend).0), "far, but in the party");
    assert!(seen.contains(&id(&w, crowd[0]).0), "the nearest");
    assert!(!seen.contains(&id(&w, crowd[29]).0), "far off in the crowd");
    assert!(out.iter().any(|o| o.conn == me));
    // Nobody comes and goes while everybody stands still.
    assert!(
        !(w.step(20).iter()).any(|o| matches!(o.msg, ServerMessage::Visibility { .. })),
        "flicker"
    );
    for conn in crowd {
        w.leave(conn);
    }
    w.step(1);
    assert_eq!(known(&w).len(), 1);
    let far = w.join_as("Far", TileCoord::new(70, 32, 0));
    w.step(1);
    assert!(
        known(&w).contains(&id(&w, far).0),
        "the whole distance again"
    );
}
