//! Legs of the triangle: what a weapon or creature stands on, what the Grip Brace does as plain gear, and what
//! an old save's fitted brace becomes on joining.

use super::combat_tests::{DOG, HOME, dog, item, scene, t};
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{Fight, ItemInfo};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use crate::script::CombatStat;
use shared::content::{GearDef, Leg};

const BRACE: u32 = 200;
const PLAIN: u32 = 201;
const JACK: u32 = 202;
const GUN: u32 = 203;

fn weapon(name: &str, leg: Option<Leg>, range: u8) -> ItemInfo {
    ItemInfo {
        wear: Some(gear_slot("main_hand")),
        gear: Some(GearDef {
            accuracy: 0,
            damage: 5,
            armour: 0,
            speed: 3,
            range,
            leg,
        }),
        ..item(name)
    }
}

fn brace() -> ItemInfo {
    ItemInfo {
        wear: Some(gear_slot("hands")),
        gear: Some(GearDef {
            accuracy: 6,
            ..GearDef::default()
        }),
        ..item("grip_brace")
    }
}

fn world_with(fight: Fight) -> TestWorld {
    let cfg = WorldConfig {
        seed: 7,
        autosave_ticks: 0,
        clinics: vec![t(30, 30)],
        dev: true,
        ..WorldConfig::default()
    };
    let mut scene = scene(fight);
    scene.items.insert(BRACE, brace());
    scene.items.insert(PLAIN, weapon("plain", None, 0));
    scene
        .items
        .insert(JACK, weapon("jack", Some(Leg::Runner), 0));
    scene.items.insert(GUN, weapon("gun", None, 7));
    TestWorld::with_scene(cfg, open_map(), scene)
}

/// A player carrying `item`, with it worn in its slot.
fn wearing(w: &mut TestWorld, item: u32) -> (ConnId, PlayerId) {
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[(0, item, 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let info = w.world.item_info[&item].clone();
    let player = w.world.players.get_mut(&id).unwrap();
    let stack = player.inventory.take(0).unwrap();
    player.worn.put(info.wear.unwrap(), stack);
    (c, id)
}

fn leg_of(w: &TestWorld, entity: u32) -> u32 {
    w.world.combat_stat_of(entity, CombatStat::Leg)
}

#[test]
fn the_brace_is_hands_gear_now() {
    let mut w = world_with(dog());
    let (_, id) = wearing(&mut w, BRACE);
    assert_eq!(w.world.combat_stat_of(id.0, CombatStat::Accuracy), 6);
    assert_eq!(w.world.combat_stat_of(id.0, CombatStat::Boost), 0);
}

#[test]
fn a_fitted_brace_from_an_old_save_comes_back_worn() {
    let mut w = world_with(dog());
    let c = w.join_with_implants(&[(3, BRACE)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let player = &w.world.players[&id];
    assert_eq!(
        player.worn.get(gear_slot("hands")).map(|s| s.item),
        Some(BRACE)
    );
    assert_eq!(w.world.combat_stat_of(id.0, CombatStat::Accuracy), 6);
}

#[test]
fn legs_come_from_the_weapon_in_hand_and_the_fight() {
    let dog = dog();
    let mut w = world_with(dog.clone());
    let (_, bare) = wearing(&mut w, PLAIN);
    // A plain melee weapon and bare hands are strikers; a gun is a lancer; the jack is a runner.
    assert_eq!(leg_of(&w, bare.0), 0);
    let (_, gunner) = wearing(&mut w, GUN);
    assert_eq!(leg_of(&w, gunner.0), 1);
    let (_, jacked) = wearing(&mut w, JACK);
    assert_eq!(leg_of(&w, jacked.0), 2);
    // The dog has no leg.
    assert_eq!(leg_of(&w, DOG), 3);

    let mut legged = dog;
    legged.leg = Some(Leg::Striker);
    let w = world_with(legged);
    assert_eq!(leg_of(&w, DOG), 0);
}

#[test]
fn the_triangle_adds_and_takes_away() {
    let w = world_with(dog());
    let edge = |a: i64, d: i64| w.world.formula("triangle", &[a, d]);
    // Striker beats lancer beats runner beats striker.
    assert_eq!(edge(0, 1), Some(10));
    assert_eq!(edge(1, 2), Some(10));
    assert_eq!(edge(2, 0), Some(10));
    // Losing the leg matchup costs the same.
    assert_eq!(edge(1, 0), Some(-10));
    assert_eq!(edge(2, 1), Some(-10));
    assert_eq!(edge(0, 2), Some(-10));
    // Equal legs, or no leg either side, is neutral.
    assert_eq!(edge(0, 0), Some(0));
    assert_eq!(edge(2, 3), Some(0));
    assert_eq!(edge(3, 0), Some(0));
}
