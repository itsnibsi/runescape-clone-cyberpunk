use super::aggression_tests::{hunter, one, target_of};
use super::away::LINGER_TICKS;
use super::combat_tests::DOG;
use super::orders::{Act, Deed, HEARD_TICKS, Order, REPORT_GAP_TICKS};
use super::player::{ConnId, PlayerId};
use super::*;
use crate::harness::TestWorld;
use crate::persist::moderation::Rank;
use shared::chat::CHAT_GAP_TICKS;
use shared::protocol::{ClientMessage, DisconnectReason, ServerMessage};

fn online(mut w: TestWorld) -> TestWorld {
    w.world.cfg.linger = true;
    w.world.cfg.orders = true;
    w
}

fn realm() -> TestWorld {
    online(TestWorld::new())
}

fn person(w: &mut TestWorld, name: &str, rank: Rank) -> ConnId {
    let x = 30 + i32::try_from(w.world.player_count()).unwrap();
    let c = w.join_with(name, TileCoord::new(x, 32, 0), |p| p.rank = rank);
    w.step(1);
    w.world.drain_acts();
    c
}

fn pid(w: &TestWorld, c: ConnId) -> PlayerId {
    w.world.player_for(c).expect("has a player")
}

/// Type a line, once the pace limit allows.
fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<Outbound> {
    w.step(u32::try_from(CHAT_GAP_TICKS).unwrap());
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(1)
}

/// What the game itself told `c`.
fn told(out: &[Outbound], c: ConnId) -> Vec<String> {
    let text = |o: &Outbound| match &o.msg {
        ServerMessage::GameMessage { text, .. } if o.conn == c => Some(text.clone()),
        _ => None,
    };
    out.iter().filter_map(text).collect()
}

/// Whether anybody at all was sent words somebody said.
fn words_arrived(out: &[Outbound]) -> bool {
    out.iter().any(|o| {
        matches!(
            o.msg,
            ServerMessage::Chat { .. } | ServerMessage::ChannelChat { .. }
        )
    })
}

fn deeds(w: &mut TestWorld) -> Vec<Deed> {
    w.world.drain_acts().into_iter().map(|a| a.deed).collect()
}

/// The words `c` was put off with, checking that the close follows them.
fn put_off(out: &[Outbound], c: ConnId) -> Option<String> {
    let mine: Vec<&ServerMessage> = out.iter().filter(|o| o.conn == c).map(|o| &o.msg).collect();
    let at = mine
        .iter()
        .position(|m| matches!(m, ServerMessage::PutOff { .. }))?;
    assert_eq!(
        mine[at + 1],
        &ServerMessage::Disconnect {
            reason: DisconnectReason::PutOff
        }
    );
    match mine[at] {
        ServerMessage::PutOff { text } => Some(text.clone()),
        _ => None,
    }
}

#[test]
fn on_a_players_own_server_there_are_no_such_words() {
    let mut w = TestWorld::new();
    let c = person(&mut w, "Ann", Rank::Operator);
    for word in [
        "/ban Bo 1d x",
        "/report Bo x",
        "/reports",
        "/save",
        "/announce x",
    ] {
        let out = say(&mut w, c, word);
        assert_eq!(
            told(&out, c),
            ["No such command. /help lists them."],
            "{word}"
        );
    }
    assert!(w.world.drain_acts().is_empty());
    let help = told(&say(&mut w, c, "/help"), c).join("\n");
    assert!(
        !help.contains("/report") && !help.contains("/ban"),
        "{help}"
    );
}

#[test]
fn a_word_needs_its_rank_and_help_lists_only_what_one_may_say() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    let may = person(&mut w, "May", Rank::Moderator);
    let op = person(&mut w, "Opal", Rank::Operator);
    for (c, word) in [
        (ann, "/mute May 1m x"),
        (ann, "/reports"),
        (may, "/ban Ann 1d x"),
    ] {
        let out = say(&mut w, c, word);
        assert_eq!(told(&out, c), ["You may not do that."], "{word}");
    }
    assert!(w.world.drain_acts().is_empty());
    let help = |w: &mut TestWorld, c| told(&say(w, c, "/help"), c).join("\n");
    let (a, m, o) = (help(&mut w, ann), help(&mut w, may), help(&mut w, op));
    assert!(a.contains("/report") && !a.contains("/mute") && !a.contains("/ban"));
    assert!(m.contains("/mute") && !m.contains("/ban"));
    assert!(o.contains("/mute") && o.contains("/ban"));
}

#[test]
fn a_name_is_quoted_known_or_the_first_word() {
    let mut w = realm();
    let op = person(&mut w, "Opal", Rank::Operator);
    person(&mut w, "Mara Voss", Rank::Player);
    let ban = |whom: &str, why: &str| Deed::Ban {
        whom: whom.into(),
        seconds: Some(7200),
        why: why.into(),
    };
    say(&mut w, op, "/ban Mara Voss 2h very rude");
    assert_eq!(deeds(&mut w), [ban("Mara Voss", "very rude")]);
    say(&mut w, op, "/ban \"Jon Kell\" 2h x");
    assert_eq!(deeds(&mut w), [ban("Jon Kell", "x")]);
    say(&mut w, op, "/ban Jon 2h x");
    assert_eq!(deeds(&mut w), [ban("Jon", "x")]);
    // Nothing but a name: all of it, so that nobody else is taken for them.
    say(&mut w, op, "/unban Jon Kell");
    assert_eq!(
        deeds(&mut w),
        [Deed::Unban {
            whom: "Jon Kell".into()
        }]
    );
    for wrong in [
        "/ban Jon Kell 2h x",
        "/ban Jon 0m x",
        "/ban Jon 400d x",
        "/ban Jon 2h",
        "/eject Mara Voss",
        "/eject Nobody x",
        "/mute Jon soon x",
        "/close one",
    ] {
        let out = say(&mut w, op, wrong);
        assert_eq!(told(&out, op).len(), 1, "{wrong}");
    }
    assert!(w.world.drain_acts().is_empty());
}

#[test]
fn the_muted_say_nothing_to_anybody_until_it_runs_out() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    let bo = person(&mut w, "Bo", Rank::Player);
    say(&mut w, ann, "/invite Bo");
    say(&mut w, bo, "/accept");
    w.order(Order::Mute {
        whom: "ann".into(),
        seconds: Some(120),
        why: "spam".into(),
    });
    let out = w.step(1);
    assert_eq!(told(&out, ann), ["You are muted for about 2 minutes: spam"]);
    for line in ["hello", "/world hello", "/p hello", "/w Bo hello"] {
        let out = say(&mut w, ann, line);
        assert!(!words_arrived(&out), "{line}");
        assert!(
            told(&out, ann)[0].starts_with("You are muted for about"),
            "{line}"
        );
    }
    // Words that say nothing to others still work.
    assert!(told(&say(&mut w, ann, "/who"), ann)[0].contains("online"));
    w.step(1200);
    assert!(words_arrived(&say(&mut w, ann, "hello")));
    w.order(Order::Mute {
        whom: "ann".into(),
        seconds: None,
        why: "x".into(),
    });
    w.step(1);
    assert_eq!(told(&say(&mut w, ann, "hello"), ann), ["You are muted."]);
    w.order(Order::Unmute { whom: "ann".into() });
    w.step(1);
    assert!(words_arrived(&say(&mut w, ann, "hello")));
}

#[test]
fn taking_over_brings_the_rank_and_mute_of_the_new_sign_in() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    w.lose(ann);
    w.step(1);
    w.world.drain_acts();
    let again = ConnId(99);
    w.queue(WorldInput::TakeOver(
        again,
        "ann".into(),
        Rank::Moderator,
        Some(u64::MAX),
    ));
    w.step(1);
    assert_eq!(deeds(&mut w), [Deed::Waiting]);
    assert_eq!(
        told(&say(&mut w, again, "hello"), again),
        ["You are muted."]
    );
}

#[test]
fn an_eject_is_no_way_out_of_a_fight_and_reaches_one_already_away() {
    let mut w = online(one(hunter()));
    let c = w.join_as("Ann", TileCoord::new(32, 32, 0));
    w.step(1);
    let id = pid(&w, c);
    w.beats(10);
    assert_eq!(target_of(&w, DOG), Some(id.0));
    w.world.drain_saves();
    let order = Order::Eject {
        whom: "ann".into(),
        why: "cheating".into(),
    };
    w.order(order.clone());
    // Already on its way when they were put off: it must not walk the character off.
    w.send(
        c,
        ClientMessage::WalkTo {
            x: 60,
            y: 32,
            run: true,
        },
    );
    let out = w.step(1);
    assert_eq!(
        put_off(&out, c).as_deref(),
        Some("An operator has put you off the server: cheating")
    );
    assert_eq!(w.world.drain_put_off(), [c]);
    assert_eq!(w.world.player_count(), 1, "the dog keeps them here");
    assert!(w.world.is_away("Ann"));
    assert_eq!(w.world.drain_saves().len(), 1);
    let stood = w.pos(c);
    w.beats(2);
    assert_eq!(w.pos(c), stood);
    // Again, on the one left standing: nothing breaks, and the longest wait is not started over.
    let since = w.world.players[&id].away;
    w.order(order);
    w.step(1);
    assert_eq!(w.world.players[&id].away, since);
}

#[test]
fn an_eject_at_peace_takes_them_out_with_a_save() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    w.lose(ann);
    w.step(1);
    assert_eq!(
        w.world.player_count(),
        1,
        "standing with nobody at the keys"
    );
    w.world.drain_saves();
    w.order(Order::Eject {
        whom: "ann".into(),
        why: "x".into(),
    });
    w.step(1);
    assert_eq!(w.world.player_count(), 0);
    assert_eq!(w.world.drain_saves().len(), 1);
}

#[test]
fn a_ban_takes_them_out_at_once_fight_or_not() {
    let mut w = online(one(hunter()));
    let c = w.join_as("Ann", TileCoord::new(32, 32, 0));
    w.step(1);
    w.beats(10);
    w.world.drain_saves();
    w.order(Order::Ban {
        whom: "ann".into(),
        seconds: Some(86_400),
        why: "theft".into(),
    });
    let out = w.step(1);
    assert_eq!(
        put_off(&out, c).as_deref(),
        Some("You are banned from this server for about 24 hours: theft")
    );
    assert_eq!(w.world.player_count(), 0);
    assert_eq!(w.world.drain_saves().len(), 1);
}

#[test]
fn a_report_takes_public_lines_and_whispers_to_the_reporter_only() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    let bo = person(&mut w, "Bo Kell", Rank::Player);
    person(&mut w, "Cyd", Rank::Player);
    say(&mut w, bo, "one");
    say(&mut w, bo, "/w Cyd secret");
    say(&mut w, bo, "/w Ann to you");
    say(&mut w, bo, "/world everyone");
    say(&mut w, bo, "/p no party");
    // Just gone, and still known by the whole name.
    w.leave(bo);
    w.step(u32::try_from(LINGER_TICKS).unwrap() + 2);
    w.world.drain_acts();
    say(&mut w, ann, "/report Bo Kell was rude");
    let acts: Vec<Act> = w.world.drain_acts();
    let [Act { by, deed, .. }] = acts.as_slice() else {
        panic!("one act: {acts:?}");
    };
    assert_eq!(by, "Ann");
    assert_eq!(
        deed,
        &Deed::Report {
            whom: "Bo Kell".into(),
            words: "was rude".into(),
            said: vec![
                "[say] one".into(),
                "[whisper] to you".into(),
                "[world] everyone".into()
            ],
        }
    );
}

#[test]
fn a_report_holds_ten_recent_lines_and_reports_are_paced() {
    let mut w = realm();
    let ann = person(&mut w, "Ann", Rank::Player);
    let bo = person(&mut w, "Bob", Rank::Player);
    say(&mut w, bo, "long ago");
    w.step(u32::try_from(HEARD_TICKS).unwrap());
    for n in 0..12 {
        say(&mut w, bo, &format!("line {n}"));
    }
    say(&mut w, ann, "/report Bob noisy");
    let Some(Deed::Report { said, .. }) = deeds(&mut w).pop() else {
        panic!("a report");
    };
    assert_eq!(said.len(), 10);
    assert_eq!(
        (said[0].as_str(), said[9].as_str()),
        ("[say] line 2", "[say] line 11")
    );
    let out = say(&mut w, ann, "/report Bob again");
    assert_eq!(told(&out, ann), ["One report every thirty seconds."]);
    assert_eq!(
        told(&say(&mut w, ann, "/report Ann me"), ann),
        ["That is you."]
    );
    w.step(u32::try_from(REPORT_GAP_TICKS).unwrap());
    say(&mut w, ann, "/report Bob again");
    assert_eq!(deeds(&mut w).len(), 1);
}

#[test]
fn commands_are_held_to_the_same_pace_as_talk() {
    let mut w = realm();
    let op = person(&mut w, "Opal", Rank::Operator);
    w.step(5);
    for _ in 0..3 {
        w.send(
            op,
            ClientMessage::Say {
                text: "/announce hi".into(),
            },
        );
    }
    w.step(1);
    assert_eq!(deeds(&mut w).len(), 1);
}

#[test]
fn save_writes_everyone() {
    let mut w = realm();
    person(&mut w, "Ann", Rank::Player);
    person(&mut w, "Bo", Rank::Player);
    w.world.drain_saves();
    w.order(Order::SaveAll);
    w.step(1);
    assert_eq!(w.world.drain_saves().len(), 2);
}
