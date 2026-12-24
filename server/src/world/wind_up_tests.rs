//! A heavy blow is shown first, and stepping off the marked tile dodges it (`combat/creatures.luau`).

use super::combat_tests::{DOG, HOME, attack, dog, scene, t};
use super::demo::open_map;
use super::player::ConnId;
use super::scene::Fight;
use super::work_fixture::{content, id_of, shipped};
use super::*;
use crate::harness::TestWorld;
use shared::constants::TICKS_PER_BEAT_U32;
use shared::protocol::{HitKind, ServerMessage};
use shared::stats::StatId;

const WARNING: u32 = 3 * TICKS_PER_BEAT_U32;

/// A sweeper that always hits, and someone beside it who will not fall.
fn arena(seed: u64) -> (TestWorld, ConnId, PlayerId) {
    arena_with(seed, 99)
}

fn arena_with(seed: u64, accuracy: u8) -> (TestWorld, ConnId, PlayerId) {
    arena_of("npc.floor_sweeper", seed, accuracy)
}

fn arena_of(key: &str, seed: u64, accuracy: u8) -> (TestWorld, ConnId, PlayerId) {
    let fight = Fight {
        health: 100_000,
        attack: accuracy,
        strength: 20,
        speed: 8,
        leash: 8,
        ..dog()
    };
    let mut scene = scene(fight);
    scene.npcs[0].npc = id_of(key);
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    w.world.set_scripts_quietly(shipped(&[]), None);
    let c = w.join_as("Me", t(HOME.0 - 1, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    attack(&mut w, c);
    (w, c, id)
}

fn marks(out: &[Outbound]) -> Vec<(TileCoord, u32)> {
    out.iter()
        .filter_map(|o| match o.msg {
            ServerMessage::WindUp {
                entity: DOG,
                at,
                ticks,
            } => Some((at, ticks)),
            _ => None,
        })
        .collect()
}

fn blows(out: &[Outbound]) -> Vec<(u32, HitKind)> {
    out.iter()
        .filter_map(|o| match o.msg {
            ServerMessage::HitKinded {
                attacker: DOG,
                damage,
                kind,
                ..
            } => Some((damage, kind)),
            _ => None,
        })
        .collect()
}

/// Everything that can be fought, guards apart, has a blow to answer, and each of them lands on who stays.
#[test]
fn every_creature_shows_some_of_its_blows() {
    let fighters: Vec<&String> = content()
        .defs
        .npcs
        .iter()
        .filter(|(_, npc)| npc.fight.as_ref().is_some_and(|f| !f.guard))
        .map(|(key, _)| key)
        .collect();
    assert!(fighters.len() >= 6, "{fighters:?}");
    for key in fighters {
        for health in [100_000, 1] {
            let (mut w, c, _) = arena_of(key, 4, 99);
            let mut shown = 0;
            let mut landed = 0;
            for _ in 0..600 {
                w.world.npcs.get_mut(&DOG).unwrap().creature.health = 100 * health;
                let out = w.step(1);
                shown += out
                    .iter()
                    .filter(|o| {
                        o.conn == c
                            && matches!(
                                o.msg,
                                ServerMessage::WindUp { ticks: 1.., .. }
                                    | ServerMessage::WindUpWide { .. }
                            )
                    })
                    .count();
                let before = w.world.npcs[&DOG].creature.landing;
                landed += usize::from(before.is_some_and(|(at, _)| at == w.world.tick))
                    * blows(&out).iter().filter(|b| b.0 > 0).count();
            }
            assert!(shown >= 3, "{key} at health {health}: {shown} shown");
            assert!(landed + 1 >= shown, "{key}: {landed} of {shown} landed");
        }
    }
}

/// On to the tick the next mark is shown; how many blows came before it.
fn until_marked(w: &mut TestWorld) -> usize {
    let mut before = 0;
    for _ in 0..400 {
        let out = w.step(1);
        before += blows(&out).len();
        if let [(at, ticks)] = marks(&out)[..] {
            assert_eq!((at, ticks), (t(HOME.0 - 1, HOME.1), WARNING));
            return before;
        }
    }
    panic!("no wind-up in 400 ticks");
}

#[test]
fn every_third_swing_is_shown_and_lands_on_who_stays() {
    let mut most = 0;
    for seed in 1..=8 {
        let (mut w, _, _) = arena(seed);
        assert_eq!(until_marked(&mut w), 2, "two plain blows first");
        assert!(blows(&w.step(WARNING - 1)).is_empty(), "not before time");
        let landed = blows(&w.step(1));
        assert_eq!(landed.len(), 1);
        most = most.max(landed[0].0);
        assert_eq!(until_marked(&mut w), 2);
    }
    // The largest plain blow at Strength 20 is 28.
    assert!(most > 28, "{most}: a heavy one is twice as hard");
}

/// What a mark says will come does come: however well armoured, whoever stays is hit, and hard.
#[test]
fn a_heavy_blow_never_misses_who_stays() {
    for seed in 1..=12 {
        let (mut w, _, id) = arena_with(seed, 1);
        w.world.players.get_mut(&id).unwrap().skills[StatId::DEFENCE.index()] = 13_034_431;
        until_marked(&mut w);
        let landed = blows(&w.step(WARNING));
        assert!(
            matches!(landed[..], [(28..=56, HitKind::Hit)]),
            "seed {seed}: {landed:?}"
        );
    }
}

#[test]
fn stepping_off_the_tile_is_a_miss_however_near() {
    for seed in 1..=8 {
        let (mut w, c, _) = arena(seed);
        until_marked(&mut w);
        w.walk(c, HOME.0 - 1, HOME.1 + 1, false);
        let home = w.world.npcs[&DOG].pos;
        assert!(blows(&w.step(WARNING - 1)).is_empty());
        assert_eq!(w.world.npcs[&DOG].pos, home, "it stands still for it");
        assert_eq!(blows(&w.step(1)), [(0, HitKind::Miss)]);
    }
}

#[test]
fn a_stun_or_a_lost_target_calls_it_off() {
    let (mut w, _, _) = arena(1);
    until_marked(&mut w);
    let until = w.world.tick + 60;
    w.world.npcs.get_mut(&DOG).unwrap().creature.stunned_until = until;
    let out = w.step(WARNING);
    assert_eq!(marks(&out), [(t(HOME.0 - 1, HOME.1), 0)]);
    assert!(blows(&out).is_empty());

    let (mut w, c, _) = arena(1);
    until_marked(&mut w);
    w.leave(c);
    w.step(WARNING);
    assert!(w.world.npcs[&DOG].creature.mark.is_none());
}
