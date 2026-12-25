//! What each creature that can be fought costs somebody of its own combat level with a pry bar and nothing else: time to
//! win, health lost, and the fish that puts it back. The table is in `docs/design/grind.md`. The boss has its own test
//! (`superintendent_tests.rs`).

use super::combat_tests::{DOG, HOME, attack, t};
use super::demo::open_map;
use super::work_fixture::{content, id_of, shipped};
use super::*;
use crate::harness::TestWorld;
use shared::combat::{Levels, START_CONSTITUTION, combat_level, max_health};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;
use shared::xp::xp_for_level;
use std::path::PathBuf;

const FIGHTS: u64 = 40;
/// What a cooked canal fish gives back.
const FISH: u64 = 30;

/// `(creature, seconds to win, percent of their health lost)`, the least and the most of each that is fine.
const CREATURES: [(&str, [u64; 2], [u64; 2]); 6] = [
    ("npc.slag_rat", [12, 32], [15, 45]),
    ("npc.feral_dog", [12, 32], [15, 45]),
    ("npc.tower_rat", [6, 24], [5, 35]),
    ("npc.floor_sweeper", [6, 24], [5, 35]),
    ("npc.scavenger", [25, 55], [45, 90]),
    ("npc.yard_shunter", [35, 75], [35, 80]),
];

/// Attack, Strength and Defence alike, at the level that makes somebody's combat level the creature's (or the least above).
fn levels_for(combat: u32) -> Levels {
    (1..=99)
        .map(|level| Levels {
            attack: level,
            strength: level,
            defence: level,
            constitution: level.max(START_CONSTITUTION),
            ranged: 1,
        })
        .find(|&levels| combat_level(levels) >= combat)
        .unwrap()
}

/// Ticks to win and health lost. Whoever fights is kept on their feet, so that a costly fight is counted to its end.
fn one(scene: &Scene, levels: Levels, seed: u64) -> (u64, u64) {
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene.clone());
    w.world.set_scripts_quietly(shipped(&[]), None);
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[(0, id_of("item.pry_bar"), 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let player = w.world.players.get_mut(&id).unwrap();
    for (stat, level) in [
        (StatId::ATTACK, levels.attack),
        (StatId::STRENGTH, levels.strength),
        (StatId::DEFENCE, levels.defence),
        (StatId::CONSTITUTION, levels.constitution),
    ] {
        player.skills[stat.index()] = xp_for_level(level);
    }
    w.send(c, ClientMessage::Equip { slot: 0 });
    attack(&mut w, c);
    let mut lost = 0;
    for tick in 0..6000 {
        w.world.players.get_mut(&id).unwrap().creature.health = max_health(levels.constitution);
        if (w.world.npcs.get(&DOG)).is_none_or(|n| n.creature.health == 0) {
            assert!(tick > 0, "nobody to fight");
            return (tick, lost);
        }
        for told in w.step(1) {
            if let ServerMessage::HitKinded { target, damage, .. } = told.msg
                && told.conn == c
                && target == id.0
            {
                lost += u64::from(damage);
            }
        }
    }
    panic!("seed {seed}: no end to it");
}

/// A tuning test: if it fails after a change of numbers, look at what it prints and decide again.
#[test]
fn every_creature_is_a_fair_fight_at_its_own_level() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let map = shared::map::load_maps(&root, &content().defs).unwrap();
    let mut whole = Scene::new(content(), &map);
    whole.spawns.clear();
    let whole = &whole;
    let off: Vec<String> = std::thread::scope(|s| {
        let running = CREATURES.map(|(key, seconds, share)| {
            s.spawn(move || {
                let mut scene = whole.clone();
                let npc = id_of(key);
                scene.npcs.retain(|n| n.npc == npc);
                scene.npcs.truncate(1);
                scene.npcs[0].pos = t(HOME.0, HOME.1);
                let levels = levels_for(content().defs.npcs[key].combat_level.unwrap());
                let (ticks, lost) = (1..=FIGHTS)
                    .map(|seed| one(&scene, levels, seed))
                    .fold((0, 0), |(a, b), (x, y)| (a + x, b + y));
                let (took, lost) = (ticks / FIGHTS / 10, lost / FIGHTS);
                let of = lost * 100 / u64::from(max_health(levels.constitution));
                let told = format!(
                    "{key}: at {} by hand, {took} s, {lost} health ({of}%), {}.{} fish",
                    levels.attack,
                    lost / FISH,
                    lost % FISH * 10 / FISH
                );
                println!("{told}");
                let fair = |n: u64, [least, most]: [u64; 2]| (least..=most).contains(&n);
                (!fair(took, seconds) || !fair(of, share)).then_some(told)
            })
        });
        running
            .into_iter()
            .filter_map(|r| r.join().unwrap())
            .collect()
    });
    assert!(off.is_empty(), "{off:#?}");
}
