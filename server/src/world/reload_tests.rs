//! Maps and definitions changed under a running world (`::reload maps`, `::reload data`).

use super::combat_tests::{BONE, DOG, HOME, attack, dog, joined, scene, t, world_with};
use super::demo::open_map;
use super::gather_tests::{HEAP, SPOT, fish, parts, ready, salvage, world};
use super::items::Spawn;
use super::scene::{ItemSpawn, Movement, Scene, SceneNpc};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::inventory::ItemStack;
use shared::protocol::{RecoveryCache, ServerMessage};

/// The settings the test worlds run with.
fn settings(w: &TestWorld) -> WorldConfig {
    w.world.cfg.clone()
}

fn apply(w: &mut TestWorld, scene: Scene, map: CollisionMap) {
    let cfg = settings(w);
    w.world.apply_maps(map, scene, cfg);
}

fn left(out: &[Outbound]) -> Vec<u32> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { left, .. } => Some(left.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn unchanged_things_keep_their_state_and_new_ones_appear() {
    let mut w = world_with(dog(), 1);
    let (c, _) = joined(&mut w);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 7;
    w.world.npcs.get_mut(&DOG).unwrap().pos = t(HOME.0 + 2, HOME.1);
    let mut next = scene(dog());
    next.npcs.push(SceneNpc {
        pos: t(HOME.0, HOME.1 + 3),
        ..next.npcs[0].clone()
    });
    apply(&mut w, next, open_map());
    assert_eq!(w.world.npcs.len(), 2);
    assert_eq!(w.world.npcs[&DOG].creature.health, 7, "the same dog");
    assert_eq!(
        w.world.npcs[&DOG].pos,
        t(HOME.0 + 2, HOME.1),
        "where it was"
    );
    let added = *w.world.npcs.keys().find(|&&id| id != DOG).unwrap();
    assert!(
        added > w.world.player_for(c).unwrap().0,
        "a new entity id, not one already given out"
    );
}

#[test]
fn a_changed_route_keeps_the_creature_and_takes_the_new_route() {
    let mut w = world_with(dog(), 1);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 7;
    let mut next = scene(dog());
    next.npcs[0].life.movement = Movement::Wander(2);
    apply(&mut w, next, open_map());
    assert_eq!(w.world.npcs[&DOG].scene.life.movement, Movement::Wander(2));
    assert_eq!(w.world.npcs[&DOG].creature.health, 7);
}

#[test]
fn a_removed_creature_leaves_view_and_the_fight_with_it_ends() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    attack(&mut w, c);
    w.beats(4);
    assert_eq!(w.world.players[&id].creature.target, Some(DOG), "fighting");
    w.world.timers.insert((DOG, "test".into()), 100);
    apply(&mut w, Scene::default(), open_map());
    let out = w.step(1);
    assert!(w.world.npcs.is_empty());
    assert!(left(&out).contains(&DOG), "it goes from the client's sight");
    let player = &w.world.players[&id];
    assert_eq!(player.creature.target, None);
    assert!(player.pending.is_none());
    assert!(w.world.timers.is_empty());
    w.beats(40);
    assert!(w.world.npcs.is_empty(), "and never comes back");
}

#[test]
fn a_dead_creature_that_was_removed_does_not_respawn_and_one_that_stayed_does() {
    for keep in [false, true] {
        let mut w = world_with(dog(), 1);
        let npc = w.world.npcs.remove(&DOG).unwrap();
        let at = w.world.tick_count() + 5;
        w.world
            .respawning
            .push(combat::Respawn { at, id: DOG, npc });
        let next = if keep { scene(dog()) } else { Scene::default() };
        apply(&mut w, next, open_map());
        assert!(w.world.npcs.is_empty(), "still dead");
        w.step(10);
        assert_eq!(w.world.npcs.contains_key(&DOG), keep);
    }
}

#[test]
fn work_at_a_removed_object_or_creature_ends() {
    for (object, npc) in [(true, false), (false, true), (false, false)] {
        let mut w = world(1, 1);
        let c = ready(&mut w);
        let id = w.world.player_for(c).unwrap();
        if object || !npc {
            salvage(&mut w, c);
        } else {
            fish(&mut w, c);
        }
        w.beats(2);
        assert!(w.world.working_at(id).is_some(), "at work");
        let (mut next, mut map) = parts();
        if object {
            next.objects.clear();
            map.remove(t(33, 32), CollisionFlags::BLOCKED);
        }
        if npc {
            next.npcs.clear();
        }
        apply(&mut w, next, map);
        w.step(2);
        assert_eq!(w.world.working_at(id).is_some(), !object && !npc);
        assert!(!(object || npc) || w.world.players[&id].animating.is_none());
        assert_eq!(w.world.objects.len(), usize::from(!object));
        assert_eq!(w.world.npcs.contains_key(&SPOT), !npc);
        assert_eq!(w.world.objects.keys().any(|k| k.0 == HEAP), !object);
    }
}

#[test]
fn work_ends_when_a_wall_comes_between_or_the_creature_is_sent_home() {
    // A fence on the edge between the worker at (32, 32) and the heap east of it.
    let mut w = world(1, 1);
    let c = ready(&mut w);
    let id = w.world.player_for(c).unwrap();
    salvage(&mut w, c);
    w.beats(2);
    assert!(w.world.working_at(id).is_some());
    let (next, mut map) = parts();
    map.add(t(32, 32), CollisionFlags::WALL_E);
    map.add(t(33, 32), CollisionFlags::WALL_W);
    apply(&mut w, next, map);
    assert!(w.world.working_at(id).is_none());

    // The spot is at another of its places, which the new map does not have.
    let mut w = world(1, 1);
    let c = ready(&mut w);
    let id = w.world.player_for(c).unwrap();
    let home = w.world.npcs[&SPOT].pos;
    let spot = w.world.npcs.get_mut(&SPOT).unwrap();
    spot.scene.life.movement = Movement::Places(vec![t(32, 31)]);
    spot.pos = t(32, 31);
    w.tele(c, 32, 30);
    fish(&mut w, c);
    w.beats(2);
    assert!(w.world.working_at(id).is_some());
    let (next, map) = parts();
    assert_eq!(next.npcs[0].life.movement, Movement::Still);
    apply(&mut w, next, map);
    assert_eq!(w.world.npcs[&SPOT].pos, home);
    assert!(w.world.working_at(id).is_none());
}

#[test]
fn a_player_under_a_new_wall_is_moved_to_the_nearest_free_tile() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    w.tele(c, 10, 10);
    let mut map = open_map();
    for x in 9..=11 {
        for y in 9..=11 {
            map.add(t(x, y), CollisionFlags::BLOCKED);
        }
    }
    apply(&mut w, scene(dog()), map);
    let at = w.world.players[&id].pos;
    assert_eq!((at.x - 10).abs().max((at.y - 10).abs()), 2, "{at:?}");
    let out = w.step(1);
    assert!(
        out.iter()
            .any(|o| o.conn == c && o.msg == ServerMessage::Teleported { at }),
        "the client is told"
    );
}

#[test]
fn a_path_through_a_new_wall_is_dropped() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    w.tele(c, 10, 10);
    w.walk(c, 20, 10, false);
    w.step(1);
    assert!(!w.world.players[&id].path.is_empty());
    let mut map = open_map();
    for y in 0..64 {
        map.add(t(15, y), CollisionFlags::BLOCKED);
    }
    apply(&mut w, scene(dog()), map);
    w.beats(20);
    assert!(w.world.players[&id].pos.x < 15);
}

#[test]
fn item_spawns_follow_the_map_and_taken_ones_stay_taken() {
    let spawn = |x: i32| ItemSpawn {
        item: BONE,
        pos: t(x, 40),
    };
    let mut first = scene(dog());
    first.spawns = vec![spawn(1), spawn(2)];
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), first);
    // The first has been picked up and is due back.
    w.world.ground.retain(|_, l| l.position != t(1, 40));
    w.world.spawns[0].back_at = Some(1_000_000);
    let mut next = scene(dog());
    next.spawns = vec![spawn(3), spawn(1)];
    apply(&mut w, next, open_map());
    let lying: Vec<TileCoord> = w.world.ground.values().map(|l| l.position).collect();
    assert_eq!(lying, vec![t(3, 40)], "2 is gone, 1 still due, 3 new");
    let due: Vec<Option<u64>> = w.world.spawns.iter().map(|s: &Spawn| s.back_at).collect();
    assert_eq!(due, vec![None, Some(1_000_000)]);
}

#[test]
fn what_lies_under_a_new_wall_moves_and_the_client_is_told() {
    let mut w = world_with(dog(), 1);
    let (_, id) = joined(&mut w);
    let at = w.world.players[&id].pos;
    let near = t(at.x + 2, at.y);
    let stack = ItemStack {
        item: BONE,
        count: 3,
    };
    w.world.lay_owned(near, stack, None, 0, 10_000);
    w.world.players.get_mut(&id).unwrap().cache = Some(RecoveryCache {
        position: near,
        items: vec![stack],
        ticks_left: 10_000,
    });
    w.step(1);
    let mut map = open_map();
    map.add(near, CollisionFlags::BLOCKED);
    apply(&mut w, scene(dog()), map);
    let out = w.step(1);
    let lying: Vec<_> = w.world.ground.values().collect();
    assert_eq!(lying.len(), 1, "neither lost nor doubled");
    assert_eq!(lying[0].stack, stack);
    let moved = lying[0].position;
    assert_eq!((moved.x - near.x).abs() + (moved.y - near.y).abs(), 1);
    assert!(out.iter().any(|o| matches!(&o.msg,
        ServerMessage::GroundItems { added, removed }
            if added.len() == 1 && added[0].position == moved && removed.len() == 1)));
    assert!(out.iter().any(|o| matches!(&o.msg,
        ServerMessage::RecoveryCache { cache: Some(c) } if c.position == moved)));
}

#[test]
fn the_spawn_point_and_clinics_are_taken_from_the_new_settings() {
    let mut w = world_with(dog(), 1);
    let cfg = WorldConfig {
        spawn: t(5, 6),
        clinics: vec![t(7, 8)],
        seed: 999,
        ..settings(&w)
    };
    w.world.apply_maps(open_map(), scene(dog()), cfg);
    assert_eq!(w.world.spawn(), t(5, 6));
    assert_eq!(w.world.cfg.clinics, vec![t(7, 8)]);
    assert_eq!(w.world.cfg.seed, 1, "the rest stays");
}

#[test]
fn the_same_reload_gives_the_same_world() {
    let run = || {
        let mut w = world_with(dog(), 3);
        let (c, _) = joined(&mut w);
        w.walk(c, 20, 20, false);
        w.step(5);
        let mut next = scene(dog());
        next.npcs[0].life.movement = Movement::Wander(3);
        next.npcs.push(SceneNpc {
            pos: t(40, 40),
            ..next.npcs[0].clone()
        });
        apply(&mut w, next, open_map());
        w.beats(40);
        w.digest()
    };
    assert_eq!(run(), run());
}

fn info(name: &str) -> scene::ItemInfo {
    scene::ItemInfo {
        name: name.into(),
        stackable: false,
        weight_g: 0,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    }
}

/// A scene with a shop that keeps ten of item 90, and that item.
fn with_shop(count: u32) -> Scene {
    let mut scene = scene(dog());
    scene.items.insert(90, info("nail"));
    scene.shops.insert(7, vec![(90, count)]);
    scene
}

#[test]
fn definitions_that_characters_depend_on_cannot_change_under_them() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), with_shop(10));
    w.world.var_info.clear();
    assert_eq!(w.world.refuses_content(&with_shop(5)), None);
    let mut gone = with_shop(10);
    gone.items.remove(&90);
    let why = w.world.refuses_content(&gone).unwrap();
    assert_eq!(why, "item.nail is gone");
    let mut stacks = with_shop(10);
    stacks.items.get_mut(&90).unwrap().stackable = true;
    assert!(w.world.refuses_content(&stacks).is_some());
    let mut dearer = with_shop(10);
    dearer.items.get_mut(&90).unwrap().value = 50;
    dearer.items.insert(91, info("new"));
    assert_eq!(w.world.refuses_content(&dearer), None);
}

#[test]
fn edited_definitions_are_taken_up_and_what_did_not_change_carries_on() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), with_shop(10));
    let dog_id = *w.world.npcs.keys().next().unwrap();
    w.world.npcs.get_mut(&dog_id).unwrap().creature.health = 7;
    let state = |w: &TestWorld| w.world.shops[&7].state().take(2).collect::<Vec<_>>();
    assert_eq!(state(&w), [90, 10]);

    let mut next = with_shop(4);
    next.items.get_mut(&90).unwrap().value = 50;
    next.items.insert(91, info("new"));
    next.shops.insert(8, vec![(91, 2)]);
    next.npcs[0].life.fight.as_mut().unwrap().health = 5;
    let cfg = settings(&w);
    w.world.apply_content(open_map(), next, cfg);
    assert_eq!(w.world.item_info[&90].value, 50);
    assert_eq!(state(&w), [90, 4], "it now keeps four");
    assert!(w.world.shops.contains_key(&8));
    let dog = &w.world.npcs[&dog_id];
    assert_eq!(dog.creature.health, 5, "no more than it can have now");

    let cfg = settings(&w);
    w.world.apply_content(open_map(), with_shop(4), cfg);
    assert!(!w.world.shops.contains_key(&8));
}
