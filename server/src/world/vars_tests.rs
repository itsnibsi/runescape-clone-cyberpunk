use super::demo::open_map;
use super::player::ConnId;
use super::scene::{Gather, Record, Scene, VarInfo};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;

const ERRAND: u32 = 3;

fn world(dev: bool) -> TestWorld {
    let cfg = WorldConfig {
        dev,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let errand = VarInfo {
        name: "errand".into(),
        default: 0,
        sync: false,
    };
    let scene = Scene {
        vars: [(ERRAND, errand)].into(),
        ..Scene::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

/// What `conn` is told in answer to `text`.
fn command(w: &mut TestWorld, conn: ConnId, text: &str) -> Vec<String> {
    w.send(conn, ClientMessage::Say { text: text.into() });
    w.step(1)
        .into_iter()
        .filter_map(|o| match o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

fn vars(w: &TestWorld, conn: ConnId) -> Vec<(u32, i32)> {
    w.world.vars(w.world.player_for(conn).unwrap())
}

#[test]
fn a_dev_server_reads_and_sets_vars_and_saves_at_once() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    assert_eq!(command(&mut w, c, "::var errand"), ["errand = 0"]);
    w.world.drain_saves();
    assert_eq!(command(&mut w, c, "::var errand 2"), ["errand = 2"]);
    assert_eq!(vars(&w, c), [(ERRAND, 2)]);
    let saves = w.world.drain_saves();
    assert_eq!(saves.last().unwrap().snapshot.vars, [(ERRAND, 2)]);
    // Back at the default there is nothing to keep.
    assert_eq!(command(&mut w, c, "::var errand 0"), ["errand = 0"]);
    assert_eq!(vars(&w, c), []);
}

#[test]
fn the_var_command_refuses_nonsense_and_ordinary_servers() {
    let mut w = world(true);
    let c = w.join();
    w.step(1);
    assert_eq!(
        command(&mut w, c, "::var nothing"),
        ["No such var: nothing"]
    );
    for bad in ["::var", "::var errand lots"] {
        assert_eq!(command(&mut w, c, bad), ["Usage: ::var <name> [value]"]);
    }
    let mut w = world(false);
    let c = w.join();
    w.step(1);
    assert_eq!(
        command(&mut w, c, "::var errand 2"),
        ["Commands are not available here."]
    );
    assert_eq!(vars(&w, c), []);
}

#[test]
fn saved_vars_come_back_and_are_part_of_the_digest() {
    let build = |value| {
        let mut w = world(false);
        let c = w.join_with_vars(&[(ERRAND, value)]);
        w.step(1);
        (vars(&w, c), w.digest())
    };
    let (kept, one) = build(1);
    assert_eq!(kept, [(ERRAND, 1)]);
    assert_ne!(one, build(2).1);
}

#[test]
fn a_minute_in_the_world_is_counted() {
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let scene = super::scene::Scene {
        playtime: Some(7),
        ..Default::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let c = w.join();
    w.beats(99);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(w.world.var(id, 7, 0), 0);
    w.beats(2);
    assert_eq!(w.world.var(id, 7, 0), 1);
}

/// The life record: the engine counts what a character has done, in vars of its own.
#[test]
fn gathering_and_being_knocked_out_go_on_the_record() {
    let scene = Scene {
        record: Record {
            gathered: Some(11),
            knocked_out: Some(12),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), scene);
    let c = w.join();
    w.beats(1);
    let id = w.world.player_for(c).unwrap();
    let gather = Gather {
        stat: StatId::FISHING,
        level: 1,
        xp: 10,
        item: 5,
        tool: None,
        chance: [100, 100],
    };
    let mut out = Vec::new();
    w.world.take_gathered(id, &gather, &mut out);
    w.world.take_gathered(id, &gather, &mut out);
    assert_eq!(w.world.var(id, 11, 0), 2);
    assert_eq!(w.world.var(id, 12, 0), 0);
    w.world.knock_out(id);
    assert_eq!(w.world.var(id, 12, 0), 1);
}
