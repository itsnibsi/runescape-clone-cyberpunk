//! The developer commands for playing things through: finding names, resets, savestates, fighting and the world.

use super::scene::{Drop, Fight, ItemInfo, ItemSpawn, NpcLife, SceneNpc, VarInfo};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::{StatId, StatTable};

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
    player(w, c).skills[StatId::FISHING.index()]
}

#[test]
fn setlevel_all_sets_every_skill() {
    let (mut w, c) = world();
    say(&mut w, c, "::setlevel all 50");
    let xp = shared::xp::xp_for_level(50);
    assert_eq!(player(&w, c).skills, vec![xp; StatTable::shipped().len()]);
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
    assert_eq!(player(&w, c).skills, StatTable::shipped().start_xp_all());
    assert_eq!(player(&w, c).inventory.items().len(), 3);
    assert_eq!(player(&w, c).vars.get(&QUEST), Some(&4));
    assert_eq!(w.pos(c), TileCoord::new(40, 41, 0));
    let last = saves.last().unwrap();
    assert!(
        last.snapshot
            .skills
            .iter()
            .all(|&(i, xp)| { xp == StatTable::shipped().start_xp(StatId(i)) })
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

const DOG: u32 = 7004;

fn dog() -> SceneNpc {
    SceneNpc {
        npc: DOG,
        name: "Feral dog".into(),
        pos: TileCoord::new(50, 50, 0),
        size: 1,
        options: vec!["Attack".into()],
        life: NpcLife {
            fight: Some(Fight {
                health: 40,
                attack: 1,
                strength: 1,
                defence: 1,
                accuracy: 0,
                damage: 0,
                armour: 0,
                speed: 4,
                leash: 8,
                respawn: 500,
                sight: 0,
                level: 1,
                guard: false,
                always: vec![Drop {
                    item: BAR,
                    count: [1, 1],
                    weight: 0,
                }],
                main: vec![Drop {
                    item: SCRIP,
                    count: [3, 3],
                    weight: 1,
                }],
                nothing: 3,
            }),
            ..NpcLife::default()
        },
    }
}

/// A world with one dog at 50, 50 and a pry bar lying at 20, 20.
fn with_dog() -> (TestWorld, ConnId) {
    let mut scene = scene();
    scene.npcs.push(dog());
    scene.bestiary.insert("feral_dog".into(), dog());
    scene.spawns.push(ItemSpawn {
        item: BAR,
        pos: TileCoord::new(20, 20, 0),
    });
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, demo::open_map(), scene);
    let c = w.join();
    w.step(1);
    (w, c)
}

#[test]
fn god_takes_no_damage_and_turns_off_again() {
    let (mut w, c) = with_dog();
    let id = w.world.player_for(c).unwrap();
    let full = player(&w, c).creature.health;
    assert_eq!(say(&mut w, c, "::god"), ["God mode is on."]);
    w.world.hurt(1, id.0, 30, shared::protocol::HitKind::Hit);
    assert_eq!(player(&w, c).creature.health, full);
    assert_eq!(say(&mut w, c, "::god"), ["God mode is off."]);
    w.world.hurt(1, id.0, 30, shared::protocol::HitKind::Hit);
    assert_eq!(player(&w, c).creature.health, full - 30);
}

#[test]
fn kill_fells_the_target_with_its_drops_and_a_respawn() {
    let (mut w, c) = with_dog();
    assert_eq!(say(&mut w, c, "::kill"), ["Attack something first."]);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.target = Some(1);
    let before = w.world.ground.len();
    w.send(
        c,
        ClientMessage::Say {
            text: "::kill".into(),
        },
    );
    w.step(1);
    assert!(!w.world.npcs.contains_key(&1));
    assert!(w.world.ground.len() > before);
    assert_eq!(w.world.respawning.len(), 1);
}

#[test]
fn drops_reports_rates_and_leaves_the_world_alone() {
    let (mut w, c) = with_dog();
    let (rng, ground) = (w.world.rng.0, w.world.ground.len());
    let id = w.world.player_for(c).unwrap();
    let mut out = Vec::new();
    w.world.command(id, "::drops feral_dog 4000", &mut out);
    let lines: Vec<String> = out
        .into_iter()
        .filter_map(|o| match o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(lines[0], "feral_dog, 4000 kills:");
    assert_eq!(lines[1], "pry_bar: 100.0% of kills, 1.0 at a time");
    assert!(lines[2].starts_with("scrip: 2") && lines[2].ends_with("3.0 at a time"));
    assert_eq!((w.world.rng.0, w.world.ground.len()), (rng, ground));
    assert!(say(&mut w, c, "::drops")[0].starts_with("Usage"));
    assert_eq!(say(&mut w, c, "::drops yeti"), ["No such creature: yeti"]);
}

#[test]
fn goto_stands_beside_the_nearest_of_that_name() {
    let (mut w, c) = with_dog();
    assert_eq!(say(&mut w, c, "::goto dog"), ["You are beside Feral dog."]);
    let dog = w.world.npcs[&1].pos;
    assert_eq!(interest::chebyshev(w.pos(c), dog), 1);
    assert_eq!(
        say(&mut w, c, "::goto yeti"),
        ["Nobody called yeti is about."]
    );
}

#[test]
fn bank_opens_anywhere() {
    let (mut w, c) = with_dog();
    w.send(
        c,
        ClientMessage::Say {
            text: "::bank".into(),
        },
    );
    let out = w.step(2);
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::BankOpened { .. }))
    );
}

#[test]
fn stops_teaches_every_stop() {
    let (mut w, c) = with_dog();
    w.world.stops.push(scene::LineStop {
        object: 99,
        board: (5, 5, 0),
        rail: (5, 6, 0),
        name: 0,
    });
    w.world.stop_names.push("Test".into());
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().known_stops.clear();
    let mut out = Vec::new();
    w.world.command(id, "::stops", &mut out);
    assert!(player(&w, c).known_stops.contains(&99));
}

#[test]
fn respawn_brings_back_the_dead_and_the_picked_up() {
    let (mut w, c) = with_dog();
    let id = w.world.player_for(c).unwrap();
    w.world.fell(id.0, 1);
    w.world.ground.clear();
    w.world.spawns[0].back_at = Some(1_000_000);
    assert_eq!(say(&mut w, c, "::respawn"), ["Back: 1 creatures, 1 items."]);
    assert!(w.world.npcs.contains_key(&1));
    assert!(w.world.spawns[0].back_at.is_none());
}
