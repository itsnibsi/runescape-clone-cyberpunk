//! Noise: what starts fights comes to it, if it can get there.

use super::combat_tests::{DOG, HOME, dog, scene, t};
use super::demo::open_map;
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;

/// Goes for people, but sees one tile only.
fn deaf_to_nothing() -> Fight {
    Fight {
        health: 100_000,
        sight: 1,
        leash: 8,
        ..dog()
    }
}

/// A creature at `HOME` and someone `away` tiles west of it.
fn world(fight: Fight, map: CollisionMap, away: i32) -> (TestWorld, u32) {
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene(fight));
    let c = w.join_as("Loud", t(HOME.0 - away, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap().0;
    (w, id)
}

fn target(w: &TestWorld) -> Option<u32> {
    w.world.npcs[&DOG].creature.target
}

#[test]
fn it_comes_from_as_far_as_the_noise_carries() {
    let (mut w, me) = world(deaf_to_nothing(), open_map(), 6);
    assert_eq!(w.world.noise(me, 5), 0);
    assert_eq!(target(&w), None);
    assert_eq!(w.world.noise(me, 6), 1);
    assert_eq!(target(&w), Some(me));
    assert_eq!(w.world.noise(me, 6), 0, "it is busy now");
}

#[test]
fn what_starts_no_fights_or_would_stray_from_home_stays() {
    let blind = Fight {
        sight: 0,
        ..deaf_to_nothing()
    };
    let (mut w, me) = world(blind, open_map(), 4);
    assert_eq!(w.world.noise(me, 8), 0);
    let guard = Fight {
        guard: true,
        ..deaf_to_nothing()
    };
    let (mut w, me) = world(guard, open_map(), 4);
    assert_eq!(w.world.noise(me, 8), 0);
    let tied = Fight {
        leash: 3,
        ..deaf_to_nothing()
    };
    let (mut w, me) = world(tied, open_map(), 4);
    assert_eq!(w.world.noise(me, 8), 0);
}

#[test]
fn it_hears_round_a_wall_but_not_out_of_a_closed_room() {
    let wall = HOME.0 - 2;
    let mut map = open_map();
    for y in HOME.1 - 3..=HOME.1 + 3 {
        map.set(t(wall, y), CollisionFlags::BLOCKED);
    }
    let (mut w, me) = world(deaf_to_nothing(), map, 4);
    assert_eq!(w.world.noise(me, 8), 1);
    let mut map = open_map();
    for d in -2..=2 {
        for at in [(d, -2), (d, 2), (-2, d), (2, d)] {
            map.set(t(HOME.0 + at.0, HOME.1 + at.1), CollisionFlags::BLOCKED);
        }
    }
    let (mut w, me) = world(deaf_to_nothing(), map, 4);
    assert_eq!(w.world.noise(me, 8), 0);
}

#[test]
fn nothing_comes_to_safe_ground() {
    let (mut w, me) = world(deaf_to_nothing(), open_map(), 4);
    let at = [HOME.0 - 4, HOME.1];
    w.world.cfg.zones = vec![shared::zones::Zone {
        kind: shared::zones::ZoneKind::Safe,
        min: at,
        max: at,
    }];
    assert_eq!(w.world.noise(me, 8), 0);
}
