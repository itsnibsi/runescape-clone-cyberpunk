#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{Scene, Unlock};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::{StatId, StatTable};
use shared::xp::{MAX_XP, xp_for_level};

fn world(dev: bool) -> TestWorld {
    let cfg = WorldConfig {
        dev,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let unlock = |level, name: &str| Unlock {
        stat: StatId::SALVAGING,
        level,
        name: name.into(),
    };
    let scene = Scene {
        unlocks: vec![unlock(1, "scrap steel"), unlock(5, "copper wire")],
        ..Scene::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

fn joined(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let c = w.join();
    w.step(1);
    (c, w.world.player_for(c).unwrap())
}

fn texts(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn gain(w: &mut TestWorld, id: PlayerId, xp: u32) -> Vec<Outbound> {
    let mut out = Vec::new();
    w.world.add_xp(id, StatId::SALVAGING, xp, &mut out);
    out
}

/// The saved XP that differs from a new character's: a save lists every stat, and what a test cares about is what moved.
pub(super) fn changed(saved: &[(u8, u32)]) -> Vec<(u8, u32)> {
    let stats = StatTable::shipped();
    let moved = |&&(i, xp): &&(u8, u32)| xp != stats.start_xp(StatId(i));
    saved.iter().filter(moved).copied().collect()
}

#[test]
fn xp_is_gained_told_and_turned_into_levels() {
    let mut w = world(false);
    let (c, id) = joined(&mut w);
    assert_eq!(w.world.level(id, StatId::SALVAGING), 1);
    let out = gain(&mut w, id, 15);
    let skill = StatId::SALVAGING.index() as u8;
    assert_eq!(
        out,
        [Outbound {
            conn: c,
            msg: ServerMessage::XpGained { skill, amount: 15 }
        }]
    );
    let told = w.step(1);
    let mut totals = StatTable::shipped().start_xp_all();
    totals[StatId::SALVAGING.index()] = 15;
    assert!(
        told.iter()
            .any(|o| o.msg == ServerMessage::Stats { xp: totals.clone() })
    );
    assert!(w.step(1).is_empty(), "only when it changes");
}

#[test]
fn a_level_up_is_one_line_naming_what_opened() {
    let mut w = world(false);
    let (_, id) = joined(&mut w);
    let out = gain(&mut w, id, xp_for_level(2));
    assert_eq!(texts(&out), ["Your Salvaging level is now 2."]);
    // Several levels at once: only the one reached, with everything passed on the way.
    let out = gain(&mut w, id, xp_for_level(7));
    assert_eq!(w.world.level(id, StatId::SALVAGING), 7);
    assert_eq!(
        texts(&out),
        ["Your Salvaging level is now 7. You can now salvage copper wire."]
    );
}

#[test]
fn xp_stops_at_the_cap() {
    let mut w = world(false);
    let (_, id) = joined(&mut w);
    gain(&mut w, id, MAX_XP);
    let out = gain(&mut w, id, 100);
    assert!(out.is_empty(), "nothing more to gain: {out:?}");
    assert_eq!(w.world.level(id, StatId::SALVAGING), 99);
}

#[test]
fn xp_is_saved_and_loaded() {
    let mut w = world(false);
    let (c, id) = joined(&mut w);
    gain(&mut w, id, 400);
    w.world.drain_saves();
    w.leave(c);
    w.step(1);
    let saved = w
        .world
        .drain_saves()
        .pop()
        .unwrap()
        .snapshot
        .unwrap()
        .skills;
    assert_eq!(changed(&saved), [(StatId::SALVAGING.index() as u8, 400)]);

    let again = w.join_with_skills(&saved);
    let out = w.step(1);
    let id = w.world.player_for(again).unwrap();
    assert_eq!(w.world.level(id, StatId::SALVAGING), 5);
    let mut totals = StatTable::shipped().start_xp_all();
    totals[StatId::SALVAGING.index()] = 400;
    assert!(
        out.iter()
            .any(|o| o.msg == ServerMessage::Stats { xp: totals.clone() })
    );
}

fn command(w: &mut TestWorld, conn: ConnId, text: &str) -> Vec<String> {
    w.send(conn, ClientMessage::Say { text: text.into() });
    texts(&w.step(1))
}

#[test]
fn a_dev_server_sets_levels() {
    let mut w = world(true);
    let (c, id) = joined(&mut w);
    w.world.drain_saves();
    assert_eq!(
        command(&mut w, c, "::setlevel fishing 15"),
        ["Fishing is now level 15."]
    );
    assert_eq!(w.world.level(id, StatId::FISHING), 15);
    let saved = w
        .world
        .drain_saves()
        .pop()
        .unwrap()
        .snapshot
        .unwrap()
        .skills;
    assert_eq!(changed(&saved), [(2, xp_for_level(15))]);
    // Down again, all the way.
    command(&mut w, c, "::setlevel fishing 1");
    assert_eq!(w.world.level(id, StatId::FISHING), 1);
}

#[test]
fn a_dev_server_grants_xp_the_real_way() {
    let mut w = world(true);
    let (c, id) = joined(&mut w);
    // Level-ups are announced as in play.
    assert_eq!(
        command(&mut w, c, "::xp fishing 83"),
        ["Your Fishing level is now 2."]
    );
    assert_eq!(w.world.level(id, StatId::FISHING), 2);
    for bad in ["::xp", "::xp fishing", "::xp fishing x"] {
        assert_eq!(command(&mut w, c, bad), ["Usage: ::xp <skill> <amount>"]);
    }
    assert_eq!(
        command(&mut w, c, "::xp sailing 3"),
        ["No such skill: sailing"]
    );
    let mut w = world(false);
    let (c, _) = joined(&mut w);
    assert!(
        !command(&mut w, c, "::xp fishing 83")
            .contains(&"Your Fishing level is now 2.".to_string())
    );
}

#[test]
fn the_level_command_refuses_nonsense_and_ordinary_servers() {
    let mut w = world(true);
    let (c, _) = joined(&mut w);
    for bad in [
        "::setlevel",
        "::setlevel fishing",
        "::setlevel fishing 0",
        "::setlevel fishing 100",
    ] {
        assert_eq!(
            command(&mut w, c, bad),
            ["Usage: ::setlevel <skill|all> <level>"]
        );
    }
    assert_eq!(
        command(&mut w, c, "::setlevel sailing 3"),
        ["No such skill: sailing"]
    );

    let mut w = world(false);
    let (c, id) = joined(&mut w);
    assert_eq!(
        command(&mut w, c, "::setlevel fishing 15"),
        ["Commands are not available here."]
    );
    assert_eq!(w.world.level(id, StatId::FISHING), 1);
}

#[test]
fn the_digest_covers_xp() {
    let mut a = world(false);
    let mut b = world(false);
    let (_, id) = joined(&mut a);
    joined(&mut b);
    assert_eq!(a.world.digest(), b.world.digest());
    gain(&mut a, id, 1);
    assert_ne!(a.world.digest(), b.world.digest());
}

#[test]
fn a_save_with_xp_above_the_cap_is_clamped_on_load() {
    let mut w = world(false);
    let skill = u8::try_from(StatId::SALVAGING.index()).unwrap();
    let c = w.join_with_skills(&[(skill, u32::MAX), (250, 5)]); // a skill index that does not exist is ignored
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(
        w.world.players[&id].skills[StatId::SALVAGING.index()],
        MAX_XP
    );
    assert_eq!(w.world.level(id, StatId::SALVAGING), 99);
}
