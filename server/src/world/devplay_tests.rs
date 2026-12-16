//! The developer commands for playing things through: finding names, resets, savestates, fighting and the world.

use super::scene::{ItemInfo, VarInfo};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::skills::Skill;

const SCRIP: u32 = 7001;
const BAR: u32 = 7002;
const QUEST: u32 = 7003;

fn item(name: &str, stackable: bool) -> ItemInfo {
    ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 0,
        wear: None,
        value: 0,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    }
}

fn scene() -> Scene {
    let mut scene = Scene::default();
    scene.items.insert(SCRIP, item("scrip", true));
    scene.items.insert(BAR, item("pry_bar", false));
    scene.vars.insert(
        QUEST,
        VarInfo {
            name: "mara_errand".into(),
            default: 0,
            sync: true,
        },
    );
    scene
}

fn world_in(dir: Option<&std::path::Path>) -> (TestWorld, ConnId) {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        marks_file: dir.map(|d| d.join("marks.toml")),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, demo::open_map(), scene());
    let c = w.join();
    w.step(1);
    (w, c)
}

fn world() -> (TestWorld, ConnId) {
    world_in(None)
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<String> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(2)
        .into_iter()
        .filter_map(|o| match o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

fn player(w: &TestWorld, c: ConnId) -> &Player {
    let id = w.world.player_for(c).unwrap();
    &w.world.players[&id]
}

#[test]
fn several_commands_on_one_line() {
    let (mut w, c) = world();
    say(
        &mut w,
        c,
        "::item scrip 5; ::item pry_bar ;::tele 40 41;::setlevel fishing 9; ::var mara_errand 3",
    );
    assert_eq!(player(&w, c).inventory.items().len(), 2);
    assert_eq!(w.pos(c), TileCoord::new(40, 41, 0));
    assert_eq!(player(&w, c).vars.get(&QUEST), Some(&3));
}

#[test]
fn find_names_what_holds_the_word() {
    let (mut w, c) = world();
    assert_eq!(say(&mut w, c, "::find pry"), ["Items: pry_bar"]);
    assert_eq!(say(&mut w, c, "::find MARA_ERR"), ["Vars: mara_errand"]);
    assert!(say(&mut w, c, "::find junction")[0].starts_with("Places: junction"));
    say(&mut w, c, "::mark zzspot");
    assert_eq!(say(&mut w, c, "::find zzspot"), ["Places: zzspot"]);
    assert_eq!(say(&mut w, c, "::find qqqqqq"), ["Nothing is called that."]);
    assert!(say(&mut w, c, "::find")[0].starts_with("Usage"));
}

#[test]
fn xp_is_listed_for_help_and_tab() {
    assert!(shared::commands::COMMANDS.iter().any(|c| c.0 == "::xp"));
}

/// A character with something in every place a reset or a savestate touches.
fn kitted(dir: Option<&std::path::Path>) -> (TestWorld, ConnId) {
    let (mut w, c) = world_in(dir);
    say(
        &mut w,
        c,
        "::item scrip 50; ::item pry_bar 2; ::setlevel fishing 30; ::var mara_errand 4; ::tele 40 41",
    );
    let id = w.world.player_for(c).unwrap();
    let p = w.world.players.get_mut(&id).unwrap();
    p.bank.add(SCRIP, 900, true);
    p.worn.add(BAR, 1, false);
    p.implants.add(BAR, 1, false);
    p.lost.push(shared::protocol::LostStack {
        item: SCRIP,
        count: 7,
        ticks_left: 100_000,
    });
    p.cache = Some(shared::protocol::RecoveryCache {
        position: TileCoord::new(10, 10, 0),
        items: vec![shared::inventory::ItemStack {
            item: BAR,
            count: 1,
        }],
        ticks_left: 100_000,
    });
    w.world.drain_saves();
    (w, c)
}

fn saved(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<SaveRequest> {
    w.world.drain_saves();
    say(w, c, text);
    w.world.drain_saves()
}

fn fishing(w: &TestWorld, c: ConnId) -> u32 {
    player(w, c).skills[Skill::Fishing.index()]
}

#[test]
fn setlevel_all_sets_every_skill() {
    let (mut w, c) = world();
    say(&mut w, c, "::setlevel all 50");
    let xp = shared::xp::xp_for_level(50);
    assert_eq!(player(&w, c).skills, Skill::ALL.map(|_| xp));
}

#[test]
fn bare_reset_and_a_bad_scope_change_nothing() {
    let (mut w, c) = kitted(None);
    for text in ["::reset", "::reset everything"] {
        assert!(say(&mut w, c, text)[0].starts_with("Usage"), "{text}");
    }
    assert_eq!(player(&w, c).inventory.items().len(), 3);
    assert!(fishing(&w, c) > 0);
}

#[test]
fn reset_skills_touches_only_skills() {
    let (mut w, c) = kitted(None);
    let saves = saved(&mut w, c, "::reset skills");
    assert_eq!(player(&w, c).skills, Skill::ALL.map(Skill::start_xp));
    assert_eq!(player(&w, c).inventory.items().len(), 3);
    assert_eq!(player(&w, c).vars.get(&QUEST), Some(&4));
    assert_eq!(w.pos(c), TileCoord::new(40, 41, 0));
    let last = saves.last().unwrap();
    assert!(
        last.snapshot
            .skills
            .iter()
            .all(|&(i, xp)| { xp == Skill::ALL[usize::from(i)].start_xp() })
    );
    assert!(last.audit.is_empty());
}

#[test]
fn reset_items_empties_every_holding_and_audits_each_item() {
    let (mut w, c) = kitted(None);
    let saves = saved(&mut w, c, "::reset items");
    let p = player(&w, c);
    assert!(p.inventory.items().is_empty() && p.worn.items().is_empty());
    assert!(p.bank.items().is_empty() && p.implants.items().is_empty());
    assert!(p.cache.is_none() && p.lost.is_empty());
    assert!(fishing(&w, c) > 0);
    assert_eq!(p.vars.get(&QUEST), Some(&4));
    let lines: Vec<(u32, i64, &str)> = saves
        .iter()
        .flat_map(|s| &s.audit)
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(lines, [(SCRIP, -957, "command"), (BAR, -5, "command")]);
    assert!(saves.last().unwrap().snapshot.inventory.is_empty());
}

#[test]
fn reset_quests_puts_vars_back_and_tells_the_client() {
    let (mut w, c) = kitted(None);
    w.send(
        c,
        ClientMessage::Say {
            text: "::reset quests".into(),
        },
    );
    let out = w.step(2);
    assert!(out.iter().any(|o| matches!(
        &o.msg,
        ServerMessage::Vars { values } if values.contains(&(QUEST, 0))
    )));
    assert!(player(&w, c).vars.is_empty());
    assert_eq!(player(&w, c).inventory.items().len(), 3);
}

#[test]
fn reset_all_is_a_new_character_at_home() {
    let (mut w, c) = kitted(None);
    let saves = saved(&mut w, c, "::reset all");
    let snap = &saves.last().unwrap().snapshot;
    assert_eq!(snap.position, TileCoord::new(32, 32, 0));
    assert_eq!(w.pos(c), TileCoord::new(32, 32, 0));
    assert!(snap.inventory.is_empty() && snap.bank.is_empty() && snap.worn.is_empty());
    assert!(snap.implants.is_empty() && snap.cache.is_none() && snap.lost.is_empty());
    assert!(snap.vars.is_empty() && snap.health.is_none());
    assert_eq!(snap.known_stops, Some(Vec::new()));
}

#[test]
fn a_reset_closes_the_bank_and_ends_the_fight() {
    let (mut w, c) = kitted(None);
    let id = w.world.player_for(c).unwrap();
    let p = w.world.players.get_mut(&id).unwrap();
    p.bank_open = true;
    p.adrenaline = 80;
    say(&mut w, c, "::reset items");
    assert!(!player(&w, c).bank_open);
    assert_eq!(player(&w, c).adrenaline, 0);
}

#[test]
fn a_savestate_brings_everything_back() {
    let dir = tempfile::tempdir().unwrap();
    let (mut w, c) = kitted(Some(dir.path()));
    let id = w.world.player_for(c).unwrap();
    let before = save_of(&w.world.players[&id]).snapshot;
    say(&mut w, c, "::save prefight");
    assert!(dir.path().join("states").join("prefight.json").is_file());
    say(&mut w, c, "::reset all");
    let saves = saved(&mut w, c, "::load prefight");
    let mut after = saves.last().unwrap().snapshot.clone();
    // Its clocks have run on by the ticks since.
    after.cache.as_mut().unwrap().ticks_left = 100_000;
    after.lost[0].ticks_left = 100_000;
    let mut before = before;
    before.cache.as_mut().unwrap().ticks_left = 100_000;
    before.lost[0].ticks_left = 100_000;
    assert_eq!(after, before);
    assert_eq!(w.pos(c), TileCoord::new(40, 41, 0));
    let gained: Vec<(u32, i64)> = saves
        .iter()
        .flat_map(|s| &s.audit)
        .map(|a| (a.item, a.count))
        .collect();
    assert_eq!(gained, [(SCRIP, 957), (BAR, 5)]);
}

#[test]
fn undo_takes_back_a_reset_and_again_takes_back_the_undo() {
    let (mut w, c) = kitted(None);
    say(&mut w, c, "::reset items");
    say(&mut w, c, "::load undo");
    assert_eq!(player(&w, c).inventory.items().len(), 3);
    say(&mut w, c, "::load undo");
    assert!(player(&w, c).inventory.items().is_empty());
}

#[test]
fn saves_are_listed_and_names_are_checked() {
    let dir = tempfile::tempdir().unwrap();
    let (mut w, c) = world_in(Some(dir.path()));
    assert!(say(&mut w, c, "::saves")[0].starts_with("No savestates"));
    say(&mut w, c, "::save b; ::save a");
    assert_eq!(say(&mut w, c, "::saves"), ["Savestates: a, b"]);
    for bad in [
        "::save",
        "::save ../out",
        "::save Upper",
        "::load",
        "::load ../x",
    ] {
        assert!(say(&mut w, c, bad)[0].starts_with("Usage"), "{bad}");
    }
    assert_eq!(say(&mut w, c, "::load nope"), ["No savestate called nope."]);
}

#[test]
fn a_savestate_from_an_older_build_migrates() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("states")).unwrap();
    let old = r#"{"schema":15,"character":{"position":{"x":45,"y":46,"plane":0},"run_energy":50,"layout":"","inventory":[{"slot":0,"item":7001,"count":3}],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100,"known_stops":null}}"#;
    std::fs::write(dir.path().join("states").join("old.json"), old).unwrap();
    let (mut w, c) = world_in(Some(dir.path()));
    say(&mut w, c, "::load old");
    assert_eq!(w.pos(c), TileCoord::new(45, 46, 0));
    assert_eq!(player(&w, c).inventory.items()[0].count, 3);
}

#[test]
fn a_bad_savestate_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("states")).unwrap();
    let unknown_item = r#"{"schema":16,"character":{"position":{"x":45,"y":46,"plane":0},"run_energy":50,"layout":"","inventory":[{"slot":0,"item":424242,"count":3}],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100,"known_stops":null,"lost":[]}}"#;
    let bad_slot = unknown_item
        .replace("424242", "7001")
        .replace("\"slot\":0", "\"slot\":250");
    let files = [
        ("junk", "not json"),
        ("future", r#"{"schema":9999,"character":{}}"#),
        ("unknown", unknown_item),
        ("slot", bad_slot.as_str()),
    ];
    for (name, text) in files {
        std::fs::write(dir.path().join("states").join(format!("{name}.json")), text).unwrap();
    }
    let (mut w, c) = kitted(Some(dir.path()));
    for (name, _) in files {
        let said = say(&mut w, c, &format!("::load {name}"));
        assert!(
            said[0].starts_with(&format!("Could not load {name}")),
            "{said:?}"
        );
        assert_eq!(w.pos(c), TileCoord::new(40, 41, 0), "{name}");
        assert_eq!(player(&w, c).inventory.items().len(), 3, "{name}");
    }
    assert!(!dir.path().join("states").join("undo.json").exists());
}
