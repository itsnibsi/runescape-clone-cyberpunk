//! The test the rework is for (ADR 0032, "a new item, NPC or fight must ship as TOML + Luau with no Rust change"): a
//! creature and a weapon that exist only as data fight by the game's rules, with their own numbers.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals and slot indices"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::Scene;
use super::*;
use crate::harness::{TestWorld, gear_slot};
use shared::content::{Content, IdLock, load_defs};
use shared::protocol::{ClientMessage, EntityKind, ServerMessage};
use std::path::{Path, PathBuf};

/// A weapon that out-hits and out-swings anything shipped, and a wolf with numbers of its own.
const EXTRA: &str = r#"
[item.test_halberd]
model = "items/shiv.tscn"
name = "Test halberd"
examine = "Exists only as data."
value = 1
weight_g = 900
tradeable = true
actions = ["Equip"]
wear = { slot = "main_hand", model = "worn/shiv.tscn" }
gear = { accuracy = 50, damage = 60, speed = 5 }

[npc.test_wolf]
name = "Test wolf"
examine = "Exists only as data."
options = ["Attack"]
combat_level = 5
model = "creatures/feral_dog.tscn"
fight = { health = 40, attack = 20, strength = 20, defence = 10, speed = 3, leash = 8, respawn = 30, sight = 4, drops = { always = [
    { item = "item.gnawed_bone" },
] } }
"#;

fn shipped() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The shipped data with `EXTRA` added and its ids assigned, as `content-check --write` would; no script is touched.
fn extended() -> (Content, Scene, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    copy(&shipped().join("data"), &dir.path().join("data"));
    std::fs::write(dir.path().join("data/zz_extra.toml"), EXTRA).unwrap();
    let defs = load_defs(dir.path()).unwrap();
    let text = std::fs::read_to_string(shipped().join("ids.lock")).unwrap();
    let mut lock = IdLock::parse(&text).unwrap();
    lock.assign(&defs).unwrap();
    std::fs::write(dir.path().join("ids.lock"), lock.to_text()).unwrap();
    let content = Content::load(dir.path()).unwrap();
    let map = shared::map::load_maps(&shipped(), &content.defs)
        .ok()
        .unwrap();
    let mut scene = Scene::new(&content, &map);
    scene.npcs.clear();
    (content, scene, dir)
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<Outbound> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(1)
}

#[test]
fn a_creature_and_a_weapon_that_exist_only_as_data_fight_by_the_rules() {
    let (content, scene, _dir) = extended();
    let halberd = content.ids.id("item.test_halberd").unwrap();
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let c = w.join_wearing(&[(gear_slot("main_hand") as u8, halberd)]);
    w.step(1);
    let me = w.world.player_for(c).unwrap();
    let made = say(&mut w, c, "::spawn test_wolf 1");
    let wolf = made
        .iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { entered, .. } => Some(entered),
            _ => None,
        })
        .flatten()
        .find(|e| matches!(e.kind, EntityKind::Npc { .. }))
        .map(|e| e.id)
        .expect("the wolf is made");
    // Numbers that matter: the wolf's own health, the weapon's reach into the formulas.
    assert_eq!(w.world.npcs[&wolf].creature.health, 40);
    w.world.npcs.get_mut(&wolf).unwrap().creature.health = 1_000_000;
    w.world.players.get_mut(&me).unwrap().creature.health = 1_000_000;
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: wolf,
            option: 0,
            run: false,
        },
    );
    let (mut mine, mut theirs) = (Vec::new(), Vec::new());
    let (mut my_ticks, mut wolf_ticks) = (Vec::new(), Vec::new());
    for _ in 0..1200 {
        let out = w.step(1);
        for (attacker, _, damage, _) in combat_tests::kinds(&out, c) {
            if attacker == me.0 {
                mine.push(damage);
                my_ticks.push(w.world.tick);
            } else if attacker == wolf {
                theirs.push(damage);
                wolf_ticks.push(w.world.tick);
            }
        }
    }
    // The halberd's damage 60 makes the largest ordinary hit (1 + 8) * (60 + 64) / 64 = 17; the wolf's strength 20
    // and no weapon make 28.
    assert!(
        mine.len() >= 20 && theirs.len() >= 40,
        "{} {}",
        mine.len(),
        theirs.len()
    );
    assert!(mine.iter().all(|&d| d <= 17), "{mine:?}");
    assert!(mine.iter().any(|&d| d > 9), "a weapon of its own: {mine:?}");
    assert!(theirs.iter().all(|&d| d <= 28), "{theirs:?}");
    assert!(
        theirs.iter().any(|&d| d > 17),
        "a creature of its own: {theirs:?}"
    );
    // The halberd swings every 5 beats and the wolf every 3, as their data says.
    let gaps: BTreeSet<u64> = wolf_ticks.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(gaps, [18].into(), "the wolf swings every three beats");
    let gaps: BTreeSet<u64> = my_ticks.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(gaps, [30].into(), "the halberd swings every five beats");
}
