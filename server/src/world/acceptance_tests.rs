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
use crate::script::{ScriptHost, read_sources};
use shared::content::{Content, IdLock, load_defs};
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, EntityKind, ServerMessage};
use shared::stats::StatId;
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

/// A gathering skill, a making skill, what they take and give, a thing to gather from, a station and a recipe.
const WORK: &str = r#"
[stat.test_foraging]
name = "Test foraging"
order = 200
group = "gathering"
data = { turn_beats = 2, gather = "Forage", start = "You start foraging.", got = "You pick {a_item}." }

[stat.test_brewing]
name = "Test brewing"
order = 201
group = "making"
data = { turn_beats = 5, make = "Brew", start = "You start brewing.", got = "You brew {a_item}." }

[item.test_moss]
model = "items/shiv.tscn"
name = "Test moss"
examine = "Exists only as data."
value = 1
weight_g = 10
tradeable = true

[item.test_tonic]
model = "items/shiv.tscn"
name = "Test tonic"
examine = "Exists only as data."
value = 1
weight_g = 10
tradeable = true

[object.test_mossbank]
model = "town/scrap_heap.tscn"
category = "salvage"
name = "Test mossbank"
examine = "Exists only as data."
width = 2
length = 2
options = ["Forage"]
data.gather = { stat = "stat.test_foraging", level = 1, xp = 7, item = "item.test_moss", chance = [100, 100] }

[object.test_still]
model = "cross/workbench.tscn"
category = "salvage"
name = "Test still"
examine = "Exists only as data."
width = 2
options = ["Brew"]

[recipe.test_tonic.data]
stat = "stat.test_brewing"
level = 1
xp = 11
station = "object.test_still"
inputs = { "item.test_moss" = 2 }
output = "item.test_tonic"
"#;

/// Where an object was placed, in the shipped map.
const HOME: &str = "maps/0_0.toml";

#[test]
fn a_skill_a_resource_and_a_recipe_that_exist_only_as_data_work() {
    let dir = tempfile::tempdir().unwrap();
    copy(&shipped().join("data"), &dir.path().join("data"));
    copy(&shipped().join("maps"), &dir.path().join("maps"));
    std::fs::write(dir.path().join("data/zz_work.toml"), WORK).unwrap();
    // The new things stand where a slag heap and a workbench stood.
    let home = dir.path().join(HOME);
    let mut text = std::fs::read_to_string(&home).unwrap();
    for (old, new) in [
        ("object.slag_heap", "object.test_mossbank"),
        ("object.workbench", "object.test_still"),
    ] {
        assert!(text.contains(old), "{old} is in {HOME}");
        text = text.replacen(&format!("\"{old}\""), &format!("\"{new}\""), 1);
    }
    std::fs::write(&home, text).unwrap();
    let defs = load_defs(dir.path()).unwrap();
    let lock = std::fs::read_to_string(shipped().join("ids.lock")).unwrap();
    let mut lock = IdLock::parse(&lock).unwrap();
    lock.assign(&defs).unwrap();
    std::fs::write(dir.path().join("ids.lock"), lock.to_text()).unwrap();
    let content = Content::load(dir.path()).unwrap();
    let map = shared::map::load_maps(dir.path(), &content.defs)
        .ok()
        .unwrap();
    let id = |key: &str| content.ids.id(key).unwrap();
    let (moss, tonic) = (id("item.test_moss"), id("item.test_tonic"));
    let mut scene = Scene::new(&content, &map);
    scene.npcs.clear();
    let stats = scene.stats.clone();
    let foraging = stats.id("stat.test_foraging").unwrap();
    let brewing = stats.id("stat.test_brewing").unwrap();
    let placed = |object: u32| *scene.objects.keys().find(|k| k.0 == object).unwrap();
    let bank = placed(id("object.test_mossbank"));
    let still = placed(id("object.test_still"));

    let cfg = WorldConfig {
        autosave_ticks: 0,
        spawn: map.spawn,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    // Every shipped script, as the server loads them: none of them knows of anything above.
    let host = ScriptHost::load(&read_sources(&shipped()).unwrap(), &content).unwrap();
    w.world.set_scripts_quietly(host, None);
    let c = w.join();
    w.step(1);
    let click = |(object, x, y, _)| ClientMessage::InteractObject {
        object,
        x,
        y,
        option: 0,
        run: true,
    };

    let mut out = Vec::new();
    w.send(c, click(bank));
    for _ in 0..600 {
        out.extend(w.step(1));
        if gather_tests::held(&w, c, moss) == 4 {
            break;
        }
    }
    assert_eq!(gather_tests::held(&w, c, moss), 4, "{out:?}");
    let said = gather_tests::texts(&out, c);
    assert!(said.contains(&"You start foraging.".into()), "{said:?}");
    assert!(said.contains(&"You pick test moss.".into()), "{said:?}");
    assert_eq!(xp_gained(&out, foraging), [7; 4]);

    // Walking to the still ends the foraging, and its window opens.
    let mut out = Vec::new();
    w.send(c, click(still));
    for _ in 0..600 {
        out.extend(w.step(1));
        let opened = |o: &Outbound| matches!(o.msg, ServerMessage::MakeOpened { .. });
        if out.iter().any(opened) {
            break;
        }
    }
    let carried = gather_tests::held(&w, c, moss);
    w.send(
        c,
        ClientMessage::Make {
            recipe: id("recipe.test_tonic"),
            amount: u32::MAX,
        },
    );
    let mut out = w.step(1);
    out.extend(w.step(200));
    assert_eq!(gather_tests::held(&w, c, tonic), carried / 2, "{out:?}");
    assert_eq!(gather_tests::held(&w, c, moss), carried % 2);
    let said = gather_tests::texts(&out, c);
    assert!(said.contains(&"You brew a test tonic.".into()), "{said:?}");
    assert_eq!(xp_gained(&out, brewing), vec![11; carried / 2]);
}

fn xp_gained(out: &[Outbound], stat: StatId) -> Vec<u32> {
    out.iter()
        .filter_map(|o| match o.msg {
            ServerMessage::XpGained { skill, amount } if usize::from(skill) == stat.index() => {
                Some(amount)
            }
            _ => None,
        })
        .collect()
}

// ---- cut 6: a shop, a bank booth and a wearable ----

/// A keeper with a shop of their own, a booth and something to wear, none of which anything else knows of.
const COUNTERS: &str = r#"
[item.test_visor]
model = "items/hard_hat.tscn"
name = "Test visor"
examine = "Exists only as data."
value = 30
weight_g = 100
tradeable = true
actions = ["Wear"]
wear = { slot = "head", model = "worn/hard_hat.tscn" }

[shop.test_kiosk]
name = "Test kiosk"
restock_beats = 2
stock = [{ item = "item.test_visor", count = 1 }]

[npc.test_dealer]
name = "Test dealer"
examine = "Exists only as data."
model = "creatures/feral_dog.tscn"
options = ["Trade"]
shop = "shop.test_kiosk"

[object.test_booth]
model = "cross/teller_window.tscn"
category = "buildings"
name = "Test booth"
examine = "Exists only as data."
options = ["Bank"]
"#;

const PLACED: &str = r#"
[[npc]]
key = "npc.test_dealer"
x = 30
y = 32

[[object]]
key = "object.test_booth"
x = 34
y = 32
rot = 0
"#;

/// The shipped data with `COUNTERS`, on a map of one empty square that places them.
fn counters() -> (Content, Scene, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    copy(&shipped().join("data"), &dir.path().join("data"));
    std::fs::write(dir.path().join("data/zz_counters.toml"), COUNTERS).unwrap();
    let defs = load_defs(dir.path()).unwrap();
    let text = std::fs::read_to_string(shipped().join("ids.lock")).unwrap();
    let mut lock = IdLock::parse(&text).unwrap();
    lock.assign(&defs).unwrap();
    std::fs::write(dir.path().join("ids.lock"), lock.to_text()).unwrap();
    let content = Content::load(dir.path()).unwrap();
    let row = format!("  \"{}\",\n", "m".repeat(64));
    let map = format!(
        "version = 2\nsquare = {{ x = 0, y = 0 }}\nspawn = {{ x = 32, y = 23 }}\n[ground]\nrows = [\n{}]\n{PLACED}",
        row.repeat(64)
    );
    std::fs::create_dir_all(dir.path().join("maps")).unwrap();
    std::fs::write(dir.path().join("maps/0_0.toml"), map).unwrap();
    let map = shared::map::load_maps(dir.path(), &content.defs).unwrap_or_else(|e| panic!("{e:?}"));
    let scene = Scene::new(&content, &map);
    (content, scene, dir)
}

#[test]
fn a_shop_a_booth_and_a_wearable_that_exist_only_as_data_work() {
    let (content, scene, _dir) = counters();
    let id = |key: &str| content.ids.id(key).unwrap();
    let (visor, scrip) = (id("item.test_visor"), id("item.scrip"));
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    // Every shipped script against the extended content, as a server would load them.
    let scripts = ScriptHost::load(&read_sources(&shipped()).unwrap(), &content).unwrap();
    w.world.set_scripts_quietly(scripts, None);
    let c = w.join_as("Customer", TileCoord::new(31, 32, 0));
    w.step(1);
    let me = w.world.player_for(c).unwrap();
    say(&mut w, c, "::item scrip 100");
    let dealer = *w.world.npcs.keys().next().unwrap();
    let send = |w: &mut TestWorld, msg: ClientMessage| {
        w.send(c, msg);
        w.step(30)
    };
    let carried = |w: &TestWorld, item: u32| -> u32 {
        let held = w.world.inventory(me);
        held.iter()
            .filter(|s| s.item == item)
            .map(|s| s.count)
            .sum()
    };

    let out = send(
        &mut w,
        ClientMessage::InteractNpc {
            entity: dealer,
            option: 0,
            run: false,
        },
    );
    let opened = out
        .iter()
        .any(|o| matches!(o.msg, ServerMessage::ShopOpened { .. }));
    assert!(opened, "{out:?}");
    w.send(
        c,
        ClientMessage::Buy {
            slot: 0,
            item: visor,
            amount: 1,
        },
    );
    w.step(1);
    assert_eq!((carried(&w, visor), carried(&w, scrip)), (1, 70));
    assert_eq!(w.world.shelf(id("shop.test_kiosk"))[0].count, 0);
    // Its own two beats, not the usual fifty.
    w.step(12);
    assert_eq!(w.world.shelf(id("shop.test_kiosk"))[0].count, 1);

    let slot = w
        .world
        .inventory(me)
        .iter()
        .find(|s| s.item == visor)
        .unwrap()
        .slot;
    send(&mut w, ClientMessage::Equip { slot });
    assert_eq!(w.world.equipment(me)[0].item, visor);

    let out = send(
        &mut w,
        ClientMessage::InteractObject {
            object: id("object.test_booth"),
            x: 34,
            y: 32,
            option: 0,
            run: false,
        },
    );
    let opened = out
        .iter()
        .any(|o| matches!(o.msg, ServerMessage::BankOpened { .. }));
    assert!(opened, "{out:?}");
    send(&mut w, ClientMessage::DepositAll { worn: true });
    send(&mut w, ClientMessage::DepositAll { worn: false });
    assert!(w.world.equipment(me).is_empty() && w.world.inventory(me).is_empty());
    let banked = w.world.bank(me);
    let slot = banked.iter().find(|s| s.item == visor).unwrap().slot;
    send(&mut w, ClientMessage::BankEquip { slot, item: visor });
    assert_eq!(w.world.equipment(me)[0].item, visor);
}
