#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, Scene};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, ServerMessage};

const SCRAP: u32 = 11;
const WRENCH: u32 = 13;
const HAT: u32 = 14;
const GLOVES: u32 = 15;
const PIPE: u32 = 16;

fn scene() -> Scene {
    let item = |name: &str, weight_g, wear| ItemInfo {
        name: name.into(),
        stackable: false,
        weight_g,
        wear,
        value: 0,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    Scene {
        items: [
            (SCRAP, item("scrap_steel", 900, None)),
            (
                WRENCH,
                item("pipe_wrench", 2400, Some(gear_slot("main_hand"))),
            ),
            (HAT, item("hard_hat", 400, Some(gear_slot("head")))),
            (GLOVES, item("work_gloves", 200, Some(gear_slot("hands")))),
            (PIPE, item("pipe", 20_000, Some(gear_slot("main_hand")))),
        ]
        .into(),
        ..Scene::default()
    }
}

fn world() -> TestWorld {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene())
}

/// A player at `x` on row 32 who has been given each of `items`.
fn joined(w: &mut TestWorld, x: i32, items: &[&str]) -> ConnId {
    let c = w.join_as(&format!("P{x}"), TileCoord::new(x, 32, 0));
    w.step(1);
    for name in items {
        let text = format!("::item {name}");
        w.send(c, ClientMessage::Say { text });
        w.step(1);
    }
    w.world.drain_saves();
    c
}

fn carried(w: &TestWorld, c: ConnId) -> Vec<(u8, u32)> {
    let id = w.world.player_for(c).unwrap();
    let items = w.world.inventory(id);
    items.iter().map(|s| (s.slot, s.item)).collect()
}

fn worn(w: &TestWorld, c: ConnId) -> Vec<(u8, u32)> {
    let id = w.world.player_for(c).unwrap();
    let items = w.world.equipment(id);
    items.iter().map(|s| (s.slot, s.item)).collect()
}

fn equip(w: &mut TestWorld, c: ConnId, slot: u8) -> Vec<Outbound> {
    w.send(c, ClientMessage::Equip { slot });
    w.step(1)
}

fn unequip(w: &mut TestWorld, c: ConnId, slot: usize) -> Vec<Outbound> {
    let slot = slot as u8;
    w.send(c, ClientMessage::Unequip { slot });
    w.step(1)
}

/// Every appearance `conn` was told of.
fn looks(out: &[Outbound], conn: ConnId) -> Vec<(u32, Vec<u32>)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Appearance { entity, worn } => Some((*entity, worn.clone())),
            _ => None,
        })
        .collect()
}

const HEAD: u8 = 0;
const MAIN: u8 = 5;

#[test]
fn equipping_moves_the_item_and_tells_the_client() {
    let mut w = world();
    let c = joined(&mut w, 32, &["scrap_steel", "pipe_wrench"]);
    let out = equip(&mut w, c, 1);
    assert_eq!(carried(&w, c), [(0, SCRAP)]);
    assert_eq!(worn(&w, c), [(MAIN, WRENCH)]);
    let told = |m: &ServerMessage| out.iter().any(|o| o.conn == c && o.msg == *m);
    assert!(told(&ServerMessage::Equipment {
        items: w.world.equipment(w.world.player_for(c).unwrap())
    }));
    assert!(told(&ServerMessage::Inventory {
        items: w.world.inventory(w.world.player_for(c).unwrap())
    }));
}

#[test]
fn a_filled_slot_swaps_even_with_a_full_inventory() {
    let mut w = world();
    let c = joined(&mut w, 32, &["pipe_wrench"]);
    equip(&mut w, c, 0);
    for name in ["pipe", "scrap_steel 28"] {
        let text = format!("::item {name}");
        w.send(c, ClientMessage::Say { text });
        w.step(1);
    }
    assert_eq!(carried(&w, c).len(), 28);
    equip(&mut w, c, 0);
    assert_eq!(worn(&w, c), [(MAIN, PIPE)]);
    assert_eq!(
        carried(&w, c)[0],
        (0, WRENCH),
        "the old one takes its place"
    );
    assert_eq!(carried(&w, c).len(), 28);
}

#[test]
fn unequipping_needs_room() {
    let mut w = world();
    let c = joined(&mut w, 32, &["hard_hat"]);
    equip(&mut w, c, 0);
    let text = "::item scrap_steel 28".to_string();
    w.send(c, ClientMessage::Say { text });
    w.step(1);
    let out = unequip(&mut w, c, gear_slot("head"));
    assert!(out.iter().any(|o| matches!(&o.msg,
        ServerMessage::GameMessage { text, .. } if text == "Your inventory is full.")));
    assert_eq!(worn(&w, c), [(HEAD, HAT)]);
    w.send(c, ClientMessage::DropItem { slot: 4 });
    unequip(&mut w, c, gear_slot("head"));
    assert!(worn(&w, c).is_empty());
    assert!(carried(&w, c).contains(&(4, HAT)), "the first free slot");
}

#[test]
fn nonsense_changes_nothing() {
    let mut w = world();
    let c = joined(&mut w, 32, &["scrap_steel"]);
    for slot in [0, 5, 27, 28, 255] {
        equip(&mut w, c, slot);
        w.send(c, ClientMessage::Unequip { slot });
        w.step(1);
    }
    assert_eq!(carried(&w, c), [(0, SCRAP)]);
    assert!(worn(&w, c).is_empty());
    assert!(w.world.drain_saves().is_empty());
}

#[test]
fn equipping_twice_in_one_tick_does_not_double_anything() {
    let mut w = world();
    let c = joined(&mut w, 32, &["hard_hat"]);
    w.send(c, ClientMessage::Equip { slot: 0 });
    w.send(c, ClientMessage::Equip { slot: 0 });
    w.step(1);
    assert_eq!(worn(&w, c), [(HEAD, HAT)]);
    assert!(carried(&w, c).is_empty());
}

#[test]
fn each_change_is_saved_at_once_with_its_audit_lines() {
    let mut w = world();
    let c = joined(&mut w, 32, &["pipe_wrench", "pipe"]);
    equip(&mut w, c, 0);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].snapshot.worn.len(), 1);
    assert_eq!(saves[0].snapshot.inventory.len(), 1);
    let lines = |s: &SaveRequest| {
        let audit = s.audit.iter();
        audit
            .map(|a| (a.item, a.count, a.reason))
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(&saves[0]), [(WRENCH, -1, "equip")]);
    equip(&mut w, c, 1);
    let saves = w.world.drain_saves();
    assert_eq!(
        lines(&saves[0]),
        [(PIPE, -1, "equip"), (WRENCH, 1, "unequip")]
    );
    unequip(&mut w, c, gear_slot("main_hand"));
    let saves = w.world.drain_saves();
    assert_eq!(lines(&saves[0]), [(PIPE, 1, "unequip")]);
    assert!(saves[0].snapshot.worn.is_empty());
}

#[test]
fn worn_things_still_weigh() {
    let cost = |wear: bool| {
        let mut w = world();
        let c = joined(&mut w, 32, &["pipe"]);
        if wear {
            equip(&mut w, c, 0);
        } else {
            w.send(c, ClientMessage::DropItem { slot: 0 });
            w.step(1);
        }
        w.walk(c, 42, 32, true);
        w.beats(3);
        RUN_ENERGY_MAX - w.world.saves_for_all()[0].snapshot.run_energy
    };
    assert!(cost(true) > cost(false), "{} {}", cost(true), cost(false));
}

#[test]
fn onlookers_see_what_shows_on_arrival_and_on_change() {
    let mut w = world();
    let a = joined(&mut w, 32, &["hard_hat", "work_gloves", "pipe_wrench"]);
    equip(&mut w, a, 0);
    equip(&mut w, a, 1);
    let a_id = w.world.player_for(a).unwrap().0;

    let b = w.join_as("B", TileCoord::new(34, 32, 0));
    let out = w.step(1);
    assert_eq!(looks(&out, b), [(a_id, vec![HAT])], "gloves do not show");
    let entered = out
        .iter()
        .position(|o| o.conn == b && matches!(o.msg, ServerMessage::Visibility { .. }));
    let dressed = out
        .iter()
        .position(|o| o.conn == b && matches!(o.msg, ServerMessage::Appearance { .. }));
    assert!(entered < dressed, "told who before what they wear");
    assert!(looks(&out, a).is_empty(), "b wears nothing");

    let out = equip(&mut w, a, 2);
    assert_eq!(looks(&out, b), [(a_id, vec![HAT, WRENCH])]);
    assert!(looks(&w.step(3), b).is_empty(), "only when it changes");
    // A change that does not show is not news.
    assert!(looks(&unequip(&mut w, a, gear_slot("hands")), b).is_empty());

    w.tele(b, 90, 32);
    unequip(&mut w, a, gear_slot("head"));
    unequip(&mut w, a, gear_slot("main_hand"));
    w.tele(b, 34, 32);
    let out = w.step(1);
    assert!(looks(&out, b).is_empty(), "they come back bare");
}

#[test]
fn a_saved_character_comes_back_dressed_even_in_things_content_lost() {
    let mut w = world();
    let c = w.join_wearing(&[(HEAD, HAT), (MAIN, 999)]);
    let out = w.step(1);
    assert_eq!(worn(&w, c), [(HEAD, HAT), (MAIN, 999)]);
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Equipment { .. }))
    );
    unequip(&mut w, c, gear_slot("main_hand"));
    assert_eq!(carried(&w, c), [(0, 999)]);
}
