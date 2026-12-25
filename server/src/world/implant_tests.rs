//! Implants: fitting and taking out, capacity, what a fitted one adds.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::combat_tests::{HOME, dog, item, scene, t};
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{Fight, Implant, ItemInfo};
use super::*;
use crate::harness::{TestWorld, implant_slot};
use shared::inventory::SlotItem;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;

const BRACE: u32 = 200;
const HEAVY: u32 = 201;
const CELL: u32 = 202;
const SECOND_BRACE: u32 = 203;

fn implant(name: &str, load: u8) -> ItemInfo {
    ItemInfo {
        implant: Some(Implant {
            slot: implant_slot("arms"),
            load,
            accuracy: 6,
        }),
        ..item(name)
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
    scene.items.insert(BRACE, implant("grip_brace", 2));
    scene.items.insert(HEAVY, implant("heavy", 60));
    scene.items.insert(SECOND_BRACE, implant("spare", 2));
    scene.items.insert(CELL, item("charge_cell"));
    TestWorld::with_scene(cfg, open_map(), scene)
}

fn world() -> TestWorld {
    world_with(dog())
}

/// A player carrying one of each of `items`, in slot order.
fn carrying(w: &mut TestWorld, items: &[u32]) -> (ConnId, PlayerId) {
    let slots: Vec<(u8, u32, u32)> = items
        .iter()
        .enumerate()
        .map(|(slot, &item)| (slot as u8, item, 1))
        .collect();
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &slots);
    w.step(1);
    w.world.drain_saves();
    (c, w.world.player_for(c).unwrap())
}

fn fitted(w: &TestWorld, id: PlayerId) -> Vec<(u8, u32)> {
    let items = w.world.players[&id].implants.items();
    items.iter().map(|s| (s.slot, s.item)).collect()
}

/// The place of the arms slot.
fn arms() -> u8 {
    implant_slot("arms") as u8
}

#[test]
fn fitting_takes_the_item_into_its_slot_saves_and_audits_it() {
    let mut w = world();
    let (c, id) = carrying(&mut w, &[BRACE]);
    assert!(w.world.fit_implant(id, BRACE));
    assert_eq!(fitted(&w, id), [(arms(), BRACE)]);
    assert!(w.world.inventory(id).is_empty());
    let saves = w.world.drain_saves();
    let save = saves.last().unwrap();
    assert_eq!(
        save.snapshot().implants,
        [SlotItem {
            slot: arms(),
            item: BRACE,
            count: 1
        }]
    );
    let audit: Vec<_> = save
        .audit
        .iter()
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(audit, [(BRACE, -1, "implant_fit")]);
    let out = w.step(1);
    let told = ServerMessage::Implants {
        items: save.snapshot().implants.clone(),
    };
    assert!(out.iter().any(|o| o.conn == c && o.msg == told));
}

#[test]
fn what_cannot_be_fitted_stays_where_it_is() {
    let mut w = world();
    let (_, id) = carrying(&mut w, &[BRACE, SECOND_BRACE, HEAVY]);
    // Not carried, and not an implant.
    assert!(!w.world.fit_implant(id, CELL));
    assert!(w.world.fit_implant(id, BRACE));
    // Its slot is taken.
    assert!(!w.world.fit_implant(id, SECOND_BRACE));
    assert!(w.world.remove_implant(id, BRACE));
    // A load of 60 against a capacity of 8.
    assert!(!w.world.fit_implant(id, HEAVY));
    assert_eq!(fitted(&w, id), []);
    assert_eq!(w.world.inventory(id).len(), 3);
}

#[test]
fn removing_gives_it_back_unless_there_is_no_room() {
    let mut w = world();
    let (c, id) = carrying(&mut w, &[BRACE]);
    assert!(!w.world.remove_implant(id, BRACE), "nothing fitted yet");
    assert!(w.world.fit_implant(id, BRACE));
    for _ in 0..28 {
        w.send(
            c,
            ClientMessage::Say {
                text: "::item bone".into(),
            },
        );
        w.step(1);
    }
    assert!(!w.world.remove_implant(id, BRACE));
    assert_eq!(fitted(&w, id), [(arms(), BRACE)]);
    w.send(c, ClientMessage::DropItem { slot: 0 });
    w.step(1);
    assert!(w.world.remove_implant(id, BRACE));
    assert_eq!(fitted(&w, id), []);
}

#[test]
fn capacity_grows_with_constitution() {
    assert_eq!(shared::implant::capacity(10), 8);
    assert_eq!(shared::implant::capacity(16), 10);
    assert_eq!(shared::implant::capacity(99), 38);
}

/// The client shows the capacity from its own copy of the rule, which must say what the script allows.
#[test]
fn the_clients_capacity_is_the_scripts() {
    let w = TestWorld::new();
    for level in 1..=99u8 {
        let allowed = w.world.formula("implant_capacity", &[i64::from(level)]);
        assert_eq!(
            allowed,
            Some(i64::from(shared::implant::capacity(level))),
            "level {level}"
        );
    }
}

#[test]
fn a_fitted_implant_adds_to_the_chance_to_hit() {
    let mut w = world();
    let (_, id) = carrying(&mut w, &[BRACE]);
    assert_eq!(w.world.stats_of(id.0).unwrap().boost, 0);
    w.world.fit_implant(id, BRACE);
    assert_eq!(w.world.stats_of(id.0).unwrap().boost, 6);
}

#[test]
fn being_knocked_out_leaves_implants_in() {
    let mut w = world();
    let (_, id) = carrying(&mut w, &[BRACE]);
    w.world.fit_implant(id, BRACE);
    w.world.knock_out(id);
    w.step(1);
    assert_eq!(fitted(&w, id), [(arms(), BRACE)]);
    assert_eq!(w.world.level(id, StatId::CONSTITUTION), 10);
}

#[test]
fn saved_implants_come_back_and_are_told() {
    let mut w = world();
    let c = w.join_with_implants(&[(arms(), BRACE)]);
    let out = w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(fitted(&w, id), [(arms(), BRACE)]);
    let told = |m: &ServerMessage| out.iter().any(|o| o.conn == c && &o.msg == m);
    assert!(told(&ServerMessage::Implants {
        items: w.world.players[&id].implants.items()
    }));
}
