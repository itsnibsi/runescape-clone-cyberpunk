#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc, SceneObject};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use shared::collision::CollisionFlags;
use shared::containers::Layout;
use shared::coords::TileCoord;
use shared::inventory::MAX_STACK;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;

const SCRAP: u32 = 11;
const SCRIP: u32 = 12;
const HAT: u32 = 14;
const WRENCH: u32 = 13;
const CAP: u32 = 17;
const NAILS: u32 = 18;
/// The booth's counter, which is also what is clicked to bank.
const WINDOW: u32 = 90;
const CLERK: u32 = 1;
const ALL: u32 = u32::MAX;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// A counter on (34, 32) with the clerk shut in behind it on (35, 32).
fn world() -> TestWorld {
    let mut map = open_map();
    for blocked in [t(34, 32), t(36, 32), t(35, 31), t(35, 33)] {
        map.add(blocked, CollisionFlags::BLOCKED);
    }
    let item = |name: &str, stackable, wear| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear,
        value: 0,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let window = SceneObject {
        when: None,
        also: Vec::new(),
        work: None,
        footprint: Footprint {
            x: 34,
            y: 32,
            width: 1,
            length: 1,
            plane: 0,
        },
        rot: 0,
        standable: false,
        options: vec!["Bank".into()],
    };
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Odile".into(),
            pos: t(35, 32),
            size: 1,
            options: vec!["Bank".into(), "Talk to".into()],
            life: NpcLife {
                says: vec!["Take a receipt.".into()],
                ..NpcLife::default()
            },
        }],
        objects: [((WINDOW, 34, 32, 0), window)].into(),
        counters: [(34, 32)].into(),
        items: [
            (SCRAP, item("scrap_steel", false, None)),
            (SCRIP, item("scrip", true, None)),
            (HAT, item("hard_hat", false, Some(gear_slot("head")))),
            (CAP, item("cap", false, Some(gear_slot("head")))),
            (NAILS, item("nails", true, Some(gear_slot("ammo")))),
            (
                WRENCH,
                item("pipe_wrench", false, Some(gear_slot("main_hand"))),
            ),
        ]
        .into(),
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, map, scene)
}

fn give(w: &mut TestWorld, c: ConnId, what: &str) {
    let text = format!("::item {what}");
    w.send(c, ClientMessage::Say { text });
    w.step(1);
}

/// A player beside the window who has been given each of `items`.
fn joined(w: &mut TestWorld, items: &[&str]) -> ConnId {
    let c = w.join_as("Banker", t(33, 32));
    w.step(1);
    for what in items {
        give(w, c, what);
    }
    w.world.drain_saves();
    c
}

fn open(w: &mut TestWorld, c: ConnId) -> Vec<Outbound> {
    w.send(
        c,
        ClientMessage::InteractObject {
            object: WINDOW,
            x: 34,
            y: 32,
            option: 0,
            run: false,
        },
    );
    w.step(1)
}

/// The same, with the bank already open.
fn at_the_bank(w: &mut TestWorld, items: &[&str]) -> ConnId {
    let c = joined(w, items);
    open(w, c);
    c
}

fn send(w: &mut TestWorld, c: ConnId, msg: ClientMessage) -> Vec<Outbound> {
    w.send(c, msg);
    w.step(1)
}

fn deposit(w: &mut TestWorld, c: ConnId, slot: u8, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::Deposit { slot, amount })
}

fn withdraw(w: &mut TestWorld, c: ConnId, slot: u8, item: u32, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::Withdraw { slot, item, amount })
}

fn list(items: Vec<SlotItem>) -> Vec<(u8, u32, u32)> {
    items.iter().map(|s| (s.slot, s.item, s.count)).collect()
}

fn banked(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    list(w.world.bank(w.world.player_for(c).unwrap()))
}

fn carried(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    list(w.world.inventory(w.world.player_for(c).unwrap()))
}

fn worn(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    list(w.world.equipment(w.world.player_for(c).unwrap()))
}

/// What the bank was said to be, in order: "opened", "changed", "closed".
fn heard(out: &[Outbound]) -> Vec<&'static str> {
    out.iter()
        .filter_map(|o| match o.msg {
            ServerMessage::BankOpened { .. } => Some("opened"),
            ServerMessage::Bank { .. } => Some("changed"),
            ServerMessage::BankClosed => Some("closed"),
            _ => None,
        })
        .collect()
}

fn told(out: &[Outbound]) -> Vec<&str> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn reaching_the_window_opens_the_bank() {
    let mut w = world();
    let c = joined(&mut w, &[]);
    let out = open(&mut w, c);
    assert_eq!(heard(&out), ["opened"]);
    assert_eq!(told(&out), [""; 0], "no placeholder reply");
}

#[test]
fn the_clerk_is_reached_across_the_counter() {
    let mut w = world();
    let c = w.join_as("Banker", t(30, 32));
    w.step(1);
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: CLERK,
            option: 0,
            run: false,
        },
    );
    let out = w.beats(4);
    assert_eq!(w.pos(c), t(33, 32));
    assert_eq!(heard(&out), ["opened"]);
    let out = send(
        &mut w,
        c,
        ClientMessage::InteractNpc {
            entity: CLERK,
            option: 1,
            run: false,
        },
    );
    assert_eq!(told(&out), ["Take a receipt."]);
}

#[test]
fn everything_stacks_and_an_amount_takes_that_many_from_the_clicked_slot_on() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel 4"]);
    let out = deposit(&mut w, c, 2, 3);
    assert_eq!(banked(&w, c), [(0, SCRAP, 3)]);
    assert_eq!(carried(&w, c), [(1, SCRAP, 1)], "slots 2, 3 and then 0");
    assert_eq!(heard(&out), ["changed"]);
    deposit(&mut w, c, 1, ALL);
    assert_eq!(banked(&w, c), [(0, SCRAP, 4)]);
    assert_eq!(carried(&w, c), []);
}

#[test]
fn part_of_a_stack_can_go_in_and_come_out() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrip 100"]);
    deposit(&mut w, c, 0, 10);
    assert_eq!(
        (banked(&w, c), carried(&w, c)),
        (vec![(0, SCRIP, 10)], vec![(0, SCRIP, 90)])
    );
    withdraw(&mut w, c, 0, SCRIP, 4);
    assert_eq!(
        (banked(&w, c), carried(&w, c)),
        (vec![(0, SCRIP, 6)], vec![(0, SCRIP, 94)])
    );
}

#[test]
fn things_that_do_not_stack_come_out_a_slot_each_and_only_as_many_as_fit() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel 28"]);
    deposit(&mut w, c, 0, ALL);
    give(&mut w, c, "hard_hat 26");
    let out = withdraw(&mut w, c, 0, SCRAP, 5);
    assert_eq!(told(&out), ["Your inventory is full."]);
    assert_eq!(banked(&w, c), [(0, SCRAP, 26)]);
    assert_eq!(&carried(&w, c)[26..], [(26, SCRAP, 1), (27, SCRAP, 1)]);
    let out = withdraw(&mut w, c, 0, SCRAP, 1);
    assert_eq!(told(&out), ["Your inventory is full."]);
    assert_eq!(banked(&w, c), [(0, SCRAP, 26)]);
}

#[test]
fn the_bank_closes_up_and_a_stale_click_takes_nothing() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel", "hard_hat", "scrip 5"]);
    send(&mut w, c, ClientMessage::DepositAll { worn: false });
    assert_eq!(banked(&w, c), [(0, SCRAP, 1), (1, HAT, 1), (2, SCRIP, 5)]);
    withdraw(&mut w, c, 0, SCRAP, 1);
    assert_eq!(banked(&w, c), [(0, HAT, 1), (1, SCRIP, 5)]);
    // The same click again, sent before the answer arrived.
    withdraw(&mut w, c, 0, SCRAP, 1);
    assert_eq!(banked(&w, c), [(0, HAT, 1), (1, SCRIP, 5)]);
    assert_eq!(carried(&w, c), [(0, SCRAP, 1)]);
}

#[test]
fn a_full_bank_takes_only_what_it_already_has() {
    let mut w = world();
    let mut bank: Vec<(u8, u32, u32)> = (0..Layout::shipped().bank)
        .map(|i| (i as u8, 1000 + i as u32, 1))
        .collect();
    bank[0] = (0, SCRIP, MAX_STACK - 1);
    let c = w.join_banking(t(33, 32), &bank);
    w.step(1);
    give(&mut w, c, "scrap_steel");
    give(&mut w, c, "scrip 5");
    open(&mut w, c);
    let out = deposit(&mut w, c, 0, 1);
    assert_eq!(told(&out), ["Your bank is full."]);
    assert_eq!(carried(&w, c), [(0, SCRAP, 1), (1, SCRIP, 5)]);
    let out = deposit(&mut w, c, 1, ALL);
    assert_eq!(told(&out), ["Your bank is full."]);
    assert_eq!(banked(&w, c)[0], (0, SCRIP, MAX_STACK));
    assert_eq!(carried(&w, c), [(0, SCRAP, 1), (1, SCRIP, 4)]);
}

#[test]
fn worn_things_go_straight_to_the_bank() {
    let mut w = world();
    let c = joined(&mut w, &["hard_hat", "pipe_wrench"]);
    send(&mut w, c, ClientMessage::Equip { slot: 0 });
    send(&mut w, c, ClientMessage::Equip { slot: 1 });
    open(&mut w, c);
    let slot = gear_slot("head") as u8;
    send(&mut w, c, ClientMessage::DepositWorn { slot });
    assert_eq!(banked(&w, c), [(0, HAT, 1)]);
    assert_eq!(worn(&w, c).len(), 1);
    send(&mut w, c, ClientMessage::DepositAll { worn: true });
    assert_eq!(banked(&w, c), [(0, HAT, 1), (1, WRENCH, 1)]);
    assert_eq!((worn(&w, c), carried(&w, c)), (vec![], vec![]));
}

#[test]
fn nothing_moves_while_the_bank_is_closed() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel", "scrip 5"]);
    deposit(&mut w, c, 1, ALL);
    send(&mut w, c, ClientMessage::BankClose);
    w.world.drain_saves();
    for msg in [
        ClientMessage::Deposit {
            slot: 0,
            amount: ALL,
        },
        ClientMessage::DepositAll { worn: false },
        ClientMessage::Withdraw {
            slot: 0,
            item: SCRIP,
            amount: 1,
        },
    ] {
        let out = send(&mut w, c, msg);
        assert_eq!((heard(&out), told(&out)), (vec![], vec![]));
    }
    assert_eq!(banked(&w, c), [(0, SCRIP, 5)]);
    assert_eq!(carried(&w, c), [(0, SCRAP, 1)]);
    assert!(w.world.drain_saves().is_empty());
}

#[test]
fn walking_off_closes_it() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel"]);
    w.walk(c, 28, 32, false);
    assert_eq!(heard(&w.step(1)), ["closed"]);
    deposit(&mut w, c, 0, 1);
    assert_eq!(banked(&w, c), []);
}

#[test]
fn closing_is_silent_and_it_can_be_opened_again_at_once() {
    let mut w = world();
    let c = at_the_bank(&mut w, &[]);
    assert_eq!(heard(&open(&mut w, c)), [""; 0], "it is open already");
    assert_eq!(heard(&send(&mut w, c, ClientMessage::BankClose)), [""; 0]);
    w.send(c, ClientMessage::BankClose);
    assert_eq!(heard(&open(&mut w, c)), ["opened"]);
}

#[test]
fn banked_items_can_be_rearranged() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrap_steel", "hard_hat", "scrip 5"]);
    send(&mut w, c, ClientMessage::DepositAll { worn: false });
    let drag = |from, to, item| ClientMessage::BankMove { from, to, item };
    send(&mut w, c, drag(0, 2, SCRAP));
    assert_eq!(banked(&w, c), [(0, SCRIP, 5), (1, HAT, 1), (2, SCRAP, 1)]);
    send(&mut w, c, drag(0, 200, SCRIP));
    assert_eq!(banked(&w, c), [(0, HAT, 1), (1, SCRAP, 1), (2, SCRIP, 5)]);
    let out = send(&mut w, c, drag(0, 1, SCRIP));
    assert_eq!(banked(&w, c)[0], (0, HAT, 1), "stale, so not moved");
    assert_eq!(heard(&out), ["changed"], "but answered");
}

#[test]
fn amounts_of_nothing_and_slots_that_are_not_there_are_ignored() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrip 5"]);
    deposit(&mut w, c, 0, 2);
    w.world.drain_saves();
    for msg in [
        ClientMessage::Deposit { slot: 0, amount: 0 },
        ClientMessage::Deposit {
            slot: 200,
            amount: 1,
        },
        ClientMessage::DepositWorn { slot: 200 },
        ClientMessage::Withdraw {
            slot: 0,
            item: SCRIP,
            amount: 0,
        },
        ClientMessage::Withdraw {
            slot: 250,
            item: SCRIP,
            amount: 1,
        },
        ClientMessage::BankMove {
            from: 250,
            to: 0,
            item: SCRIP,
        },
    ] {
        send(&mut w, c, msg);
    }
    assert_eq!(
        (banked(&w, c), carried(&w, c)),
        (vec![(0, SCRIP, 2)], vec![(0, SCRIP, 3)])
    );
    assert!(w.world.drain_saves().is_empty());
}

#[test]
fn something_the_content_no_longer_has_can_still_be_taken_out_and_put_back() {
    let mut w = world();
    let c = w.join_banking(t(33, 32), &[(0, 999, 3)]);
    w.step(1);
    open(&mut w, c);
    withdraw(&mut w, c, 0, 999, 2);
    assert_eq!(carried(&w, c), [(0, 999, 1), (1, 999, 1)]);
    deposit(&mut w, c, 0, ALL);
    assert_eq!(banked(&w, c), [(0, 999, 3)]);
}

#[test]
fn every_deposit_and_withdrawal_saves_at_once_with_its_audit_line() {
    let mut w = world();
    let c = at_the_bank(&mut w, &["scrip 5"]);
    deposit(&mut w, c, 0, 3);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(list(saves[0].snapshot().bank.clone()), [(0, SCRIP, 3)]);
    assert_eq!(list(saves[0].snapshot().inventory.clone()), [(0, SCRIP, 2)]);
    let lines = |s: &SaveRequest| -> Vec<(u32, i64, &str)> {
        s.audit
            .iter()
            .map(|a| (a.item, a.count, a.reason))
            .collect()
    };
    assert_eq!(lines(&saves[0]), [(SCRIP, -3, "bank_deposit")]);
    withdraw(&mut w, c, 0, SCRIP, 1);
    let saves = w.world.drain_saves();
    assert_eq!(lines(&saves[0]), [(SCRIP, 1, "bank_withdraw")]);
    w.leave(c);
    w.step(1);
    let left = w.world.drain_saves();
    assert_eq!(list(left[0].snapshot().bank.clone()), [(0, SCRIP, 2)]);
}

fn bank_equip(w: &mut TestWorld, c: ConnId, slot: u8, item: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::BankEquip { slot, item })
}

const HEAD: u8 = 0;

#[test]
fn gear_goes_on_straight_from_the_bank() {
    let mut w = world();
    let c = w.join_banking(t(33, 32), &[(0, HAT, 2)]);
    w.step(1);
    open(&mut w, c);
    w.world.drain_saves();
    let out = bank_equip(&mut w, c, 0, HAT);
    assert_eq!(worn(&w, c), [(HEAD, HAT, 1)]);
    assert_eq!(banked(&w, c), [(0, HAT, 1)]);
    assert_eq!(carried(&w, c), []);
    assert_eq!(heard(&out), ["changed"]);
    let saves = w.world.drain_saves();
    let lines: Vec<(u32, i64, &str)> = saves[0]
        .audit
        .iter()
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(lines, [(HAT, 1, "bank_withdraw"), (HAT, -1, "equip")]);
}

#[test]
fn what_was_worn_goes_to_the_bank_even_a_full_one() {
    let mut w = world();
    let mut bank: Vec<(u8, u32, u32)> = (0..Layout::shipped().bank)
        .map(|i| (i as u8, 1000 + i as u32, 1))
        .collect();
    bank[0] = (0, HAT, 1);
    let c = w.join_banking(t(33, 32), &bank);
    w.step(1);
    give(&mut w, c, "cap");
    send(&mut w, c, ClientMessage::Equip { slot: 0 });
    open(&mut w, c);
    bank_equip(&mut w, c, 0, HAT);
    assert_eq!(worn(&w, c), [(HEAD, HAT, 1)]);
    assert_eq!(banked(&w, c)[0], (0, CAP, 1), "into the place it left");
    assert_eq!(banked(&w, c).len(), Layout::shipped().bank);
}

#[test]
fn with_no_room_for_what_was_worn_nothing_changes() {
    let mut w = world();
    let mut bank: Vec<(u8, u32, u32)> = (0..Layout::shipped().bank)
        .map(|i| (i as u8, 1000 + i as u32, 1))
        .collect();
    bank[0] = (0, HAT, 2); // taking one leaves the slot in use
    let c = w.join_banking(t(33, 32), &bank);
    w.step(1);
    give(&mut w, c, "cap");
    send(&mut w, c, ClientMessage::Equip { slot: 0 });
    open(&mut w, c);
    let out = bank_equip(&mut w, c, 0, HAT);
    assert_eq!(told(&out), ["Your bank is full."]);
    assert_eq!(worn(&w, c), [(HEAD, CAP, 1)]);
    assert_eq!(banked(&w, c)[0], (0, HAT, 2));
}

#[test]
fn only_gear_seen_in_an_open_bank_can_be_put_on_from_it() {
    let mut w = world();
    let c = w.join_banking(t(33, 32), &[(0, SCRAP, 1), (1, HAT, 1)]);
    w.step(1);
    bank_equip(&mut w, c, 1, HAT); // not open
    open(&mut w, c);
    w.world.drain_saves();
    bank_equip(&mut w, c, 0, SCRAP); // not wearable
    bank_equip(&mut w, c, 0, HAT); // stale
    bank_equip(&mut w, c, 200, HAT);
    assert_eq!(worn(&w, c), []);
    assert_eq!(banked(&w, c), [(0, SCRAP, 1), (1, HAT, 1)]);
    assert!(w.world.drain_saves().is_empty());
}

/// `worn` nails on, `banked` more in an open bank.
fn piled(w: &mut TestWorld, worn: u32, banked: u32) -> ConnId {
    let c = w.join_banking(t(33, 32), &[(0, NAILS, banked)]);
    w.step(1);
    give(w, c, &format!("nails {worn}"));
    send(w, c, ClientMessage::Equip { slot: 0 });
    open(w, c);
    w.world.drain_saves();
    c
}

fn ammo_slot() -> u8 {
    gear_slot("ammo") as u8
}

#[test]
fn from_the_bank_the_whole_stack_goes_onto_the_pile() {
    let mut w = world();
    let c = piled(&mut w, 5, 7);
    bank_equip(&mut w, c, 0, NAILS);
    assert_eq!(worn(&w, c), [(ammo_slot(), NAILS, 12)]);
    assert_eq!(banked(&w, c), []);
    assert_eq!(carried(&w, c), []);
    let saves = w.world.drain_saves();
    let lines: Vec<(u32, i64, &str)> = saves[0]
        .audit
        .iter()
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(lines, [(NAILS, 7, "bank_withdraw"), (NAILS, -7, "equip")]);
}

#[test]
fn a_pile_stops_at_the_most_a_stack_holds() {
    let mut w = world();
    let c = piled(&mut w, MAX_STACK - 3, 10);
    bank_equip(&mut w, c, 0, NAILS);
    assert_eq!(worn(&w, c), [(ammo_slot(), NAILS, MAX_STACK)]);
    assert_eq!(banked(&w, c), [(0, NAILS, 7)]);
    w.world.drain_saves();
    bank_equip(&mut w, c, 0, NAILS);
    assert_eq!(worn(&w, c), [(ammo_slot(), NAILS, MAX_STACK)]);
    assert_eq!(banked(&w, c), [(0, NAILS, 7)]);
    assert!(w.world.drain_saves().is_empty());
}
