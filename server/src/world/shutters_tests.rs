//! Ten minutes in the tower's east arcade by each way of working a shutter, on the real content, to see that neither
//! is always right.

use super::interaction::Target;
use super::work_fixture::{content, id_of};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::content::Content;
use shared::map::WorldMap;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;
use std::path::PathBuf;

const MINUTES: u32 = 10;
const SEEDS: u64 = 12;
const SHUTTERS: [(i32, i32); 6] = [
    (46, 151),
    (46, 147),
    (46, 143),
    (46, 139),
    (46, 135),
    (46, 131),
];

#[derive(Debug, Default, Clone, Copy)]
struct Took {
    wire: u32,
    hurt: u32,
    fighting: u32,
}

/// Someone who works the nearest shutter that has anything left, and fights back when bitten.
fn ten_minutes(content: &Content, map: &WorldMap, option: u8, level: u8, seed: u64) -> Took {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let (shutter, wire) = (id_of("object.wire_shutter"), id_of("item.copper_wire"));
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut scene = Scene::new(content, map);
    // The rest of the world only costs time.
    scene.npcs.retain(|n| n.pos.plane == -1 && n.pos.y > 100);
    let mut w = TestWorld::with_scene(cfg, map.collision.clone(), scene);
    let scripts = ScriptHost::load(&read_sources(&root).unwrap(), content).unwrap();
    w.world.set_scripts_quietly(scripts, None);
    let c = w.join_carrying(
        TileCoord::new(44, 151, -1),
        &[(0, id_of("item.pry_bar"), 1)],
    );
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    for stat in [StatId::ATTACK, StatId::STRENGTH, StatId::DEFENCE] {
        w.world.players.get_mut(&id).unwrap().skills[stat.index()] =
            shared::xp::xp_for_level(level);
    }
    w.send(c, ClientMessage::Equip { slot: 0 });
    let mut took = Took::default();
    let mut biter = None;
    for _ in 0..MINUTES * 600 {
        for o in w.step(1) {
            if let ServerMessage::HitKinded {
                attacker,
                target,
                damage,
                ..
            } = o.msg
                && target == id.0
            {
                took.hurt += damage;
                biter = Some(attacker);
            }
        }
        // As someone who eats in time would.
        let player = w.world.players.get_mut(&id).unwrap();
        player.creature.health = player.creature.health.max(40);
        took.fighting += u32::from(player.creature.target.is_some());
        if player.creature.target.is_none()
            && player.pending.is_none()
            && let Some(entity) = biter.take()
        {
            w.send(
                c,
                ClientMessage::InteractNpc {
                    entity,
                    option: 0,
                    run: false,
                },
            );
            continue;
        }
        let idle =
            player.creature.target.is_none() && player.pending.is_none() && player.path.is_empty();
        let here = player.pos;
        if !idle || w.world.runs.keys().any(|k| k.0 == id.0) {
            continue;
        }
        let full =
            |&(x, y): &(i32, i32)| !w.world.is_exhausted(Target::Object((shutter, x, y, -1)));
        let near = (SHUTTERS.into_iter().filter(full)).min_by_key(|s| (s.1 - here.y).abs());
        if let Some((x, y)) = near {
            let msg = ClientMessage::InteractObject {
                object: shutter,
                x,
                y,
                option,
                run: false,
            };
            w.send(c, msg);
        }
    }
    let inventory = w.world.inventory(id);
    took.wire = (inventory.iter().filter(|s| s.item == wire))
        .map(|s| s.count)
        .sum();
    took.fighting /= 6 * MINUTES;
    took
}

/// The mean of several runs side by side. `fighting` is in percent of the time.
fn mean(content: &Content, map: &WorldMap, option: u8, level: u8) -> Took {
    std::thread::scope(|s| {
        let runs: Vec<_> = (1..=SEEDS)
            .map(|seed| s.spawn(move || ten_minutes(content, map, option, level, seed)))
            .collect();
        let n = u32::try_from(SEEDS).unwrap();
        let took: Vec<Took> = runs.into_iter().map(|r| r.join().unwrap()).collect();
        let of = |f: fn(&Took) -> u32| took.iter().map(f).sum::<u32>() / n;
        Took {
            wire: of(|t| t.wire),
            hurt: of(|t| t.hurt),
            fighting: of(|t| t.fighting),
        }
    })
}

/// A tuning test: if it fails after a change of numbers or of the arcade, look at the four results and decide again.
#[test]
fn ripping_pays_a_good_fighter_and_not_a_new_one() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let map = shared::map::load_maps(&root, &content().defs).unwrap();
    let both = |level| [0, 1].map(|option| mean(content(), &map, option, level));
    let [pry, rip] = both(1);
    assert!(pry.wire > rip.wire, "level 1: {pry:?} {rip:?}");
    assert!(pry.hurt < rip.hurt, "level 1: {pry:?} {rip:?}");
    let [pry, rip] = both(15);
    assert!(pry.wire < rip.wire, "level 15: {pry:?} {rip:?}");
    assert!(pry.hurt < rip.hurt, "level 15: {pry:?} {rip:?}");
}
