//! What answering a creature's tells is worth: the shipped creatures fought at even level by someone who only stands and
//! swings, someone who dodges and someone who parries. Figures: `docs/design/combat.md`.

use super::combat_tests::{DOG, HOME, attack, t};
use super::demo::open_map;
use super::player::ConnId;
use super::work_fixture::{content, id_of, shipped};
use super::*;
use crate::harness::TestWorld;
use shared::combat::PARRY_TICKS;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;
use std::path::PathBuf;

const FIGHTS: u64 = 24;
/// Ticks a tile takes at a run, for whoever comes back from a dodge.
const TICKS_A_TILE: u64 = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    Stands,
    Dodges,
    Parries,
}

/// Ticks to win and health lost, summed or on average.
#[derive(Debug, Default, Clone, Copy)]
struct Fought {
    ticks: u64,
    hurt: u64,
}

fn hurt_in(out: &[Outbound], c: ConnId, id: PlayerId) -> u64 {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match o.msg {
            ServerMessage::HitKinded { target, damage, .. } if target == id.0 => {
                Some(u64::from(damage))
            }
            _ => None,
        })
        .sum()
}

/// One fight to the end. `delay` is how many ticks late every answer arrives, on top of a person's own spread.
fn one(scene: &Scene, way: Way, seed: u64, delay: u64) -> Fought {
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
    let fight = scene.npcs[0].life.fight.as_ref().unwrap();
    let player = w.world.players.get_mut(&id).unwrap();
    for (stat, level) in [
        (StatId::ATTACK, fight.attack),
        (StatId::STRENGTH, fight.strength),
        (StatId::DEFENCE, fight.defence),
    ] {
        player.skills[stat.index()] = shared::xp::xp_for_level(level);
    }
    w.send(c, ClientMessage::Equip { slot: 0 });
    w.send(
        c,
        ClientMessage::SetAutoAbilities {
            abilities: vec![id_of("ability.haymaker")],
        },
    );
    attack(&mut w, c);
    let mut took = Fought::default();
    let mut back_at = None;
    for tick in 0..6000 {
        w.world.players.get_mut(&id).unwrap().creature.health = 100;
        let Some(foe) = (w.world.npcs.get(&DOG)).filter(|n| n.creature.health > 0) else {
            assert!(tick > 0, "nobody to fight");
            took.ticks = tick;
            return took;
        };
        if let Some(mark) = foe.creature.mark {
            let left = mark.until.saturating_sub(w.world.tick);
            // They press as the tile flashes, a little sooner or later each time.
            let press = PARRY_TICKS.saturating_sub((seed + mark.until) % 3 + delay);
            if way == Way::Parries && mark.reach == 0 {
                if left == press.max(1) {
                    w.send(c, ClientMessage::Parry);
                }
            } else if way != Way::Stands && back_at.is_none() && left <= press.max(2) {
                w.send(c, ClientMessage::Dodge);
                took.hurt += hurt_in(&w.step(1), c, id);
                let off = i32::try_from(mark.reach).unwrap() + 1;
                let player = w.world.players.get_mut(&id).unwrap();
                player.pos = t(HOME.0 - 1 - off, HOME.1);
                player.steering.free = true;
                back_at = Some(mark.until + u64::from(mark.reach + 1) * TICKS_A_TILE);
            }
        } else if back_at.is_some_and(|at| w.world.tick >= at) {
            back_at = None;
            let beside = w.world.npcs[&DOG].pos;
            let player = w.world.players.get_mut(&id).unwrap();
            player.pos = t(beside.x - 1, beside.y);
            player.steering.free = false;
            attack(&mut w, c);
        }
        took.hurt += hurt_in(&w.step(1), c, id);
    }
    panic!("{way:?}, seed {seed}: no end to it");
}

/// The average fight against the shipped `key`.
fn fought(whole: &Scene, key: &str, way: Way, delay: u64) -> Fought {
    let mut scene = whole.clone();
    let npc = id_of(key);
    scene.npcs.retain(|n| n.npc == npc);
    scene.npcs.truncate(1);
    scene.npcs[0].pos = t(HOME.0, HOME.1);
    let mut sum = Fought::default();
    for seed in 1..=FIGHTS {
        let took = one(&scene, way, seed, delay);
        sum.ticks += took.ticks;
        sum.hurt += took.hurt;
    }
    Fought {
        ticks: sum.ticks / FIGHTS,
        hurt: sum.hurt / FIGHTS,
    }
}

/// A tuning test: if it fails after a change of numbers, look at what it prints and decide again.
#[test]
fn answering_wins_sooner_and_hurts_less() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let map = shared::map::load_maps(&root, &content().defs).unwrap();
    let mut scene = Scene::new(content(), &map);
    scene.spawns.clear();
    let scene = &scene;
    std::thread::scope(|s| {
        for key in ["npc.feral_dog", "npc.scavenger", "npc.yard_shunter"] {
            s.spawn(move || {
                let stands = fought(scene, key, Way::Stands, 0);
                assert!(stands.hurt < 100, "{key} fells who only stands: {stands:?}");
                // Two ticks: a connection 200 ms slow.
                for (way, delay) in [(Way::Dodges, 0), (Way::Parries, 2)] {
                    let took = fought(scene, key, way, delay);
                    let told = format!("{key}: stands {stands:?}, {way:?} {took:?}");
                    println!("{told}");
                    assert!(took.ticks * 100 <= stands.ticks * 80, "{told}");
                    assert!(took.hurt * 2 <= stands.hurt, "{told}");
                }
            });
        }
    });
}
