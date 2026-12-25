use super::combat_tests::{BONE, DOG, HOME, attack, dog, health, scene, swings, t};
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{Fight, SceneNpc};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, HitKind};
use shared::stats::StatId;
use shared::xp::xp_for_level;

/// The second NPC of a scene.
const OTHER: u32 = 2;

/// A dog of combat level 3 that goes for people within 4 tiles. It outlasts the test.
pub(super) fn hunter() -> Fight {
    Fight {
        health: 100_000,
        sight: 4,
        ..dog()
    }
}

/// Hits often and hard, and watches 5 tiles.
fn guard() -> Fight {
    Fight {
        health: 100_000,
        attack: 99,
        strength: 99,
        defence: 99,
        sight: 5,
        guard: true,
        ..dog()
    }
}

fn world(npcs: &[(Fight, TileCoord)], map: CollisionMap) -> TestWorld {
    let mut scene = scene(dog());
    let template = scene.npcs.remove(0);
    for (fight, pos) in npcs {
        let mut npc: SceneNpc = template.clone();
        npc.pos = *pos;
        npc.life.fight = Some(fight.clone());
        if fight.guard {
            npc.options = Vec::new();
        }
        scene.npcs.push(npc);
    }
    let cfg = WorldConfig {
        seed: 3,
        autosave_ticks: 0,
        clinics: vec![t(10, 10)],
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, map, scene)
}

pub(super) fn one(fight: Fight) -> TestWorld {
    world(&[(fight, t(HOME.0, HOME.1))], open_map())
}

/// A new character, combat level 3, at the spawn: three tiles west of `HOME`.
fn joined(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let c = w.join();
    w.step(1);
    (c, w.world.player_for(c).unwrap())
}

pub(super) fn target_of(w: &TestWorld, npc: u32) -> Option<u32> {
    w.world.npcs[&npc].creature.target
}

fn safe(w: &mut TestWorld, min: [i32; 2], max: [i32; 2]) {
    w.world.cfg.zones = vec![shared::zones::Zone {
        kind: shared::zones::ZoneKind::Safe,
        min,
        max,
    }];
}

#[test]
fn an_aggressive_creature_goes_for_someone_it_sees() {
    let mut w = one(hunter());
    let (c, id) = joined(&mut w);
    let out = w.beats(12);
    assert_eq!(target_of(&w, DOG), Some(id.0));
    assert!(swings(&out, c).iter().any(|s| s.0 == DOG));
    // Standing idle, the player answers.
    assert!(swings(&out, c).iter().any(|s| s.0 == id.0));
}

#[test]
fn a_creature_with_no_sight_waits_to_be_hit() {
    let mut w = one(dog());
    let (c, id) = joined(&mut w);
    let out = w.beats(20);
    assert_eq!(target_of(&w, DOG), None);
    assert!(swings(&out, c).is_empty());
    assert_eq!(health(&w, id), 100);
}

#[test]
fn it_sees_no_farther_than_its_sight() {
    let mut w = one(hunter());
    let c = w.join_as("Far", t(HOME.0 - 5, HOME.1));
    w.beats(10);
    assert_eq!(target_of(&w, DOG), None);
    w.tele(c, HOME.0 - 4, HOME.1);
    w.step(1);
    assert!(target_of(&w, DOG).is_some());
}

#[test]
fn someone_more_than_twice_its_level_is_left_alone() {
    // Combat level 3 against 3 x 2: attack and strength decide it.
    for (level, attacked) in [(6, true), (7, false)] {
        let mut w = one(Fight {
            level: 3,
            ..hunter()
        });
        // Out of its sight until the level is set.
        let c = w.join_as("Old hand", t(10, 32));
        w.step(1);
        let id = w.world.player_for(c).unwrap();
        let skills = &mut w.world.players.get_mut(&id).unwrap().skills;
        let mut needed = 1;
        while shared::combat::combat_level(shared::combat::Levels::from_xp(skills)) < level {
            needed += 1;
            skills[StatId::DEFENCE.index()] = xp_for_level(needed);
        }
        assert_eq!(
            shared::combat::combat_level(shared::combat::Levels::from_xp(skills)),
            level
        );
        w.tele(c, HOME.0 - 3, HOME.1);
        w.beats(3);
        assert_eq!(target_of(&w, DOG).is_some(), attacked, "level {level}");
    }
}

#[test]
fn it_does_not_see_through_a_wall() {
    let mut map = open_map();
    for y in 28..=36 {
        map.add(
            t(33, y),
            CollisionFlags::BLOCKED | CollisionFlags::BLOCK_PROJECTILE,
        );
    }
    let mut w = world(&[(hunter(), t(HOME.0, HOME.1))], map);
    joined(&mut w);
    w.beats(10);
    assert_eq!(target_of(&w, DOG), None);
}

#[test]
fn nothing_starts_on_safe_ground_from_either_side() {
    // The player is on safe ground, then the creature is.
    for (min, max) in [([0, 0], [32, 60]), ([35, 0], [60, 60])] {
        let mut w = one(hunter());
        safe(&mut w, min, max);
        let (c, id) = joined(&mut w);
        let out = w.beats(12);
        assert_eq!(target_of(&w, DOG), None);
        assert!(swings(&out, c).is_empty());
        assert_eq!(health(&w, id), 100);
    }
}

#[test]
fn it_does_not_go_for_someone_beyond_its_leash_from_home() {
    let mut w = one(Fight {
        leash: 2,
        ..hunter()
    });
    joined(&mut w);
    w.beats(10);
    assert_eq!(target_of(&w, DOG), None);
}

#[test]
fn a_guard_goes_for_a_creature_that_starts_fights_and_nothing_else() {
    let post = t(HOME.0 + 3, HOME.1);
    let mut w = world(&[(dog(), t(HOME.0, HOME.1)), (guard(), post)], open_map());
    joined(&mut w);
    w.beats(10);
    assert_eq!(target_of(&w, OTHER), None, "a peaceful dog and a player");

    let mut w = world(
        &[(hunter(), t(HOME.0, HOME.1)), (guard(), post)],
        open_map(),
    );
    w.beats(4);
    assert_eq!(target_of(&w, OTHER), Some(DOG));
    assert!(w.world.npcs[&DOG].creature.health < 100_000);
}

#[test]
fn what_a_guard_kills_drops_nothing() {
    let weak = Fight {
        health: 5,
        ..hunter()
    };
    let mut w = world(
        &[(weak, t(HOME.0, HOME.1)), (guard(), t(HOME.0 + 1, HOME.1))],
        open_map(),
    );
    w.beats(6);
    assert!(!w.world.npcs.contains_key(&DOG), "it should be dead");
    assert!(w.world.ground.is_empty());
}

#[test]
fn what_you_mostly_killed_still_drops_for_you_when_a_guard_finishes_it() {
    let tough = Fight {
        health: 1000,
        ..hunter()
    };
    let mut w = world(
        &[
            (tough, t(HOME.0, HOME.1)),
            (guard(), t(HOME.0 + 20, HOME.1)),
        ],
        open_map(),
    );
    let (c, id) = joined(&mut w);
    attack(&mut w, c);
    w.beats(40);
    assert!(w.world.npcs[&DOG].creature.dealt_by_players() > 0);
    // All but one point of it was the player's work; the guard turns up for the last.
    w.world.npcs.get_mut(&DOG).unwrap().creature.dealt = [(id.0, 999)].into();
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 1;
    let xp = w.world.players[&id].skills[StatId::ATTACK.index()];
    w.world.hurt(OTHER, DOG, 50, HitKind::Hit);
    assert!(!w.world.npcs.contains_key(&DOG));
    assert_eq!(w.world.players[&id].skills[StatId::ATTACK.index()], xp);
    let character = w.world.players[&id].character_id;
    let bone = w
        .world
        .ground
        .values()
        .find(|g| g.stack.item == BONE)
        .unwrap();
    assert_eq!(bone.owner, Some(character));
}

#[test]
fn a_guard_cannot_be_attacked() {
    let mut w = world(&[(guard(), t(HOME.0, HOME.1))], open_map());
    let (c, _) = joined(&mut w);
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: DOG,
            option: 0,
            run: false,
        },
    );
    w.beats(4);
    assert_eq!(health_of_npc(&w, DOG), 100_000);
}

fn health_of_npc(w: &TestWorld, npc: u32) -> u32 {
    w.world.npcs[&npc].creature.health
}
