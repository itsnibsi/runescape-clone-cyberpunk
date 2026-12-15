//! The look-at-it developer commands: splats, health, effects, bookmarks, help.

use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, Effect, HitKind, ServerMessage};

fn dev_world(marks_file: Option<std::path::PathBuf>) -> TestWorld {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        marks_file,
        ..WorldConfig::default()
    };
    TestWorld::with_map(cfg, demo::open_map())
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<Outbound> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(2)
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
fn hit_shows_a_splat_and_does_no_damage() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::hit guarded 7");
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::HitKinded {
            damage: 7,
            kind: HitKind::Guarded,
            ..
        }
    )));
    let hurt = out
        .iter()
        .any(|o| matches!(o.msg, ServerMessage::Health { current, max, .. } if current < max));
    assert!(!hurt);
}

#[test]
fn hit_with_a_bad_kind_or_count_says_the_usage() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    for bad in ["::hit", "::hit nonsense", "::hit hit 99999", "::hit hit x"] {
        let out = say(&mut w, c, bad);
        assert!(told(&out).iter().any(|t| t.starts_with("Usage")), "{bad}");
        assert!(
            !out.iter()
                .any(|o| matches!(o.msg, ServerMessage::HitKinded { .. }))
        );
    }
}

#[test]
fn hurt_never_kills_and_heal_stops_at_the_maximum() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::hurt 30");
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::Health {
            current: 70,
            max: 100,
            ..
        }
    )));
    let out = say(&mut w, c, "::hurt 9999");
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Health { current: 1, .. }))
    );
    let out = say(&mut w, c, "::heal full");
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Health { current: 100, .. }))
    );
    let out = say(&mut w, c, "::hurt 10");
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Health { current: 90, .. }))
    );
    let out = say(&mut w, c, "::heal 500");
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Health { current: 100, .. }))
    );
    let out = say(&mut w, c, "::heal lots");
    assert!(told(&out).iter().any(|t| t.starts_with("Usage")));
}

#[test]
fn effect_is_shown_for_the_given_time() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    let out = say(&mut w, c, "::effect stunned 3");
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::Effect {
            effect: Effect::Stunned,
            ticks: 30,
            ..
        }
    )));
    let out = say(&mut w, c, "::effect stunned 0");
    assert!(told(&out).iter().any(|t| t.starts_with("Usage")));
}

#[test]
fn the_commands_are_refused_on_an_ordinary_server() {
    let mut w = TestWorld::with_map(
        WorldConfig {
            autosave_ticks: 0,
            ..WorldConfig::default()
        },
        demo::open_map(),
    );
    let c = w.join();
    w.step(1);
    for text in [
        "::hit hit",
        "::hurt 5",
        "::heal full",
        "::effect stunned",
        "::mark a",
        "::help",
    ] {
        let out = say(&mut w, c, text);
        assert_eq!(told(&out), ["Commands are not available here."], "{text}");
    }
}

#[test]
fn marks_are_saved_listed_used_and_removed() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dev").join("marks.toml");
    let mut w = dev_world(Some(file.clone()));
    let c = w.join();
    w.step(1);
    let here = w.pos(c);
    say(&mut w, c, "::mark spot");
    say(&mut w, c, "::tele junction");
    let out = say(&mut w, c, "::marks");
    assert!(told(&out)[0].contains("spot"));
    say(&mut w, c, "::tele hill");
    assert_ne!(w.pos(c), here);
    say(&mut w, c, "::tele spot");
    assert_eq!(w.pos(c), here);
    // It outlives the server.
    assert_eq!(devtools::read_marks(&file).get("spot"), Some(&here));
    let out = say(&mut w, c, "::unmark spot");
    assert_eq!(told(&out), ["Removed spot."]);
    assert!(devtools::read_marks(&file).is_empty());
}

#[test]
fn a_mark_wins_over_a_built_in_place_which_stays_reachable_by_prefix() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    let here = w.pos(c);
    say(&mut w, c, "::mark hill");
    say(&mut w, c, "::tele junction");
    say(&mut w, c, "::tele hill");
    assert_eq!(w.pos(c), here);
    say(&mut w, c, "::tele place:hill");
    assert_eq!(w.pos(c), TileCoord::new(28, 73, 0));
}

#[test]
fn bad_mark_names_are_refused() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    for bad in [
        "::mark",
        "::mark Upper",
        &format!("::mark {}", "a".repeat(25)),
    ] {
        let out = say(&mut w, c, bad);
        assert!(told(&out).iter().any(|t| t.starts_with("Usage")), "{bad}");
    }
    assert!(told(&say(&mut w, c, "::marks"))[0].starts_with("No marks"));
}

#[test]
fn a_mark_on_a_blocked_tile_is_refused_politely() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("marks.toml");
    let wall = TileCoord::new(40, 40, 0);
    std::fs::write(&file, "[marks]\nwall = [40, 40, 0]\n").unwrap();
    let mut map = demo::open_map();
    map.add(wall, CollisionFlags::BLOCKED);
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        marks_file: Some(file),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, map);
    let c = w.join();
    w.step(1);
    let from = w.pos(c);
    let out = say(&mut w, c, "::tele wall");
    assert_eq!(w.pos(c), from);
    assert!(told(&out).contains(&"You cannot stand there.".to_string()));
}

#[test]
fn help_lists_everything_or_filters() {
    let mut w = dev_world(None);
    let c = w.join();
    w.step(1);
    let all = told(&say(&mut w, c, "::help"));
    assert_eq!(all.len(), shared::commands::COMMANDS.len());
    let some = told(&say(&mut w, c, "::help mark"));
    assert!(some.iter().all(|t| t.contains("mark")) && some.len() >= 3);
    assert_eq!(
        told(&say(&mut w, c, "::help zzzz")),
        ["No command matches that."]
    );
}
