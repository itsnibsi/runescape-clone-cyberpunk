//! Death and the recovery cache: nothing is duplicated, and nothing is lost without a line saying why.

use super::cache::CACHE_WARNING_TICKS;
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{ItemInfo, Scene};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use crate::persist::SaveRequest;
use shared::inventory::ItemStack;
use shared::protocol::{ClientMessage, LostStack, RecoveryCache, ServerMessage};

/// Fifteen minutes, as `combat/death.luau` says.
const CACHE_TICKS: u32 = 9000;
const BONE: u32 = 100;
/// The shipped `item.scrip`: the shop scripts name the money by key.
const COIN: u32 = 3;
const CLUB: u32 = 102;
const COUNTER: u32 = 500;
const CLINIC: (i32, i32) = (30, 30);
const FIELD: (i32, i32) = (40, 32);

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn stack(item: u32, count: u32) -> ItemStack {
    ItemStack { item, count }
}

fn item(name: &str, stackable: bool) -> ItemInfo {
    ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    }
}

fn world() -> TestWorld {
    let club = ItemInfo {
        wear: Some(gear_slot("main_hand")),
        ..item("club", false)
    };
    let scene = Scene {
        items: [
            (BONE, item("bone", false)),
            (COIN, item("coin", true)),
            (CLUB, club),
        ]
        .into(),
        currency: COIN,
        shops: [(COUNTER, Vec::new())].into(),
        buy_backs: [(COUNTER, 3)].into(),
        ..Scene::default()
    };
    let cfg = WorldConfig {
        autosave_ticks: 0,
        clinics: vec![t(CLINIC.0, CLINIC.1)],
        dev: true,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

/// Someone out in the field carrying two bones and fifty coins, with a club in hand.
fn carrier(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let c = w.join_carrying(
        t(FIELD.0, FIELD.1),
        &[(0, BONE, 1), (1, COIN, 50), (5, BONE, 1)],
    );
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let worn = &mut w.world.players.get_mut(&id).unwrap().worn;
    assert!(worn.put(gear_slot("main_hand"), stack(CLUB, 1)));
    w.world.drain_saves();
    (c, id)
}

fn cache(w: &TestWorld, id: PlayerId) -> Option<&RecoveryCache> {
    w.world.players[&id].cache.as_ref()
}

fn carried(w: &TestWorld, id: PlayerId) -> Vec<(u32, u32)> {
    let items = w.world.inventory(id);
    items.into_iter().map(|s| (s.item, s.count)).collect()
}

fn audit(saves: &[SaveRequest]) -> Vec<(u32, i64, &'static str)> {
    saves
        .iter()
        .flat_map(|s| &s.audit)
        .map(|a| (a.item, a.count, a.reason))
        .collect()
}

fn said(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn told_cache(out: &[Outbound], conn: ConnId) -> Vec<Option<RecoveryCache>> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::RecoveryCache { cache } => Some(cache.clone()),
            _ => None,
        })
        .collect()
}

fn recover(w: &mut TestWorld, c: ConnId) {
    w.send(c, ClientMessage::RecoverCache { run: true });
}

#[test]
fn dying_moves_the_bag_into_a_cache_and_leaves_what_is_worn() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.world.knock_out(id);
    let out = w.step(1);
    assert_eq!(w.pos(c), t(CLINIC.0, CLINIC.1));
    assert!(carried(&w, id).is_empty());
    assert_eq!(w.world.equipment(id).len(), 1);
    let held = cache(&w, id).unwrap();
    assert_eq!(held.position, t(FIELD.0, FIELD.1));
    assert_eq!(held.items, vec![stack(BONE, 2), stack(COIN, 50)]);
    assert!(held.ticks_left >= CACHE_TICKS - 1);
    assert_eq!(told_cache(&out, c).len(), 1);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1, "bag and cache change in one save");
    assert!(saves[0].snapshot().inventory.is_empty());
    assert_eq!(saves[0].snapshot().cache.as_ref().unwrap().items.len(), 2);
    assert_eq!(
        audit(&saves),
        vec![
            (BONE, -1, "cache_store"),
            (COIN, -50, "cache_store"),
            (BONE, -1, "cache_store"),
        ]
    );
}

#[test]
fn dying_empty_handed_leaves_no_cache() {
    let mut w = world();
    let c = w.join();
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.knock_out(id);
    let out = w.step(1);
    assert_eq!(cache(&w, id), None);
    assert!(told_cache(&out, c).is_empty());
}

fn held_for_sale(w: &TestWorld, id: PlayerId) -> Vec<(u32, u32)> {
    let lost = &w.world.players[&id].lost;
    lost.iter().map(|s| (s.item, s.count)).collect()
}

#[test]
fn dying_again_before_fetching_the_first_haul_loses_the_first() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(100);
    let me = w.world.players.get_mut(&id).unwrap();
    assert!(me.inventory.add(BONE, 1, false));
    me.pos = t(20, 20);
    w.world.knock_out(id);
    let held = cache(&w, id).unwrap();
    assert_eq!(held.position, t(20, 20));
    assert_eq!(held.items, vec![stack(BONE, 1)]);
    assert_eq!(held.ticks_left, CACHE_TICKS);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 2)], "and no cash");
}

#[test]
fn dying_again_empty_handed_leaves_the_old_cache_as_it_is() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(100);
    let before = cache(&w, id).cloned();
    w.world.knock_out(id);
    assert_eq!(cache(&w, id).cloned(), before);
}

#[test]
fn walking_back_and_recovering_returns_everything() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(1);
    w.world.drain_saves();
    recover(&mut w, c);
    let out = w.beats(20);
    let at = w.pos(c);
    assert!(
        (at.x - FIELD.0).abs() + (at.y - FIELD.1).abs() <= 1,
        "{at:?}"
    );
    assert_eq!(carried(&w, id), vec![(BONE, 1), (BONE, 1), (COIN, 50)]);
    assert_eq!(cache(&w, id), None);
    assert_eq!(told_cache(&out, c), vec![None]);
    let saves = w.world.drain_saves();
    assert_eq!(
        audit(&saves),
        vec![(BONE, 2, "cache_take"), (COIN, 50, "cache_take")]
    );
    assert_eq!(saves.last().unwrap().snapshot().cache, None);
}

#[test]
fn what_does_not_fit_stays_in_the_cache() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.world.knock_out(id);
    let me = w.world.players.get_mut(&id).unwrap();
    assert!(me.inventory.add(CLUB, 27, false));
    recover(&mut w, c);
    let out = w.beats(20);
    let held = cache(&w, id).unwrap();
    assert_eq!(held.items, vec![stack(BONE, 1), stack(COIN, 50)]);
    assert_eq!(carried(&w, id).len(), 28);
    assert!(said(&out).iter().any(|m| m.contains("still in the cache")));
}

#[test]
fn the_cache_warns_then_is_lost_when_its_time_runs_out() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(1);
    w.world.drain_saves();
    let out = w.step(CACHE_TICKS - CACHE_WARNING_TICKS);
    assert!(said(&out).iter().any(|m| m.contains("one minute")));
    assert!(cache(&w, id).is_some());
    let out = w.step(CACHE_WARNING_TICKS);
    assert_eq!(cache(&w, id), None);
    assert_eq!(told_cache(&out, c), vec![None]);
    assert!(said(&out).iter().any(|m| m.contains("gone")));
    let saves = w.world.drain_saves();
    assert_eq!(
        audit(&saves),
        vec![(BONE, -2, "cache_lost"), (COIN, -50, "cache_lost")]
    );
    assert_eq!(saves.last().unwrap().snapshot().cache, None);
}

#[test]
fn the_clock_stops_while_you_are_logged_out() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(100);
    w.world.drain_saves();
    w.leave(c);
    w.step(1);
    let saved = w
        .world
        .drain_saves()
        .pop()
        .unwrap()
        .snapshot()
        .cache
        .clone()
        .unwrap();
    w.step(CACHE_TICKS * 2);
    let again = w.join_with_cache(saved.clone());
    let out = w.step(1);
    let id = w.world.player_for(again).unwrap();
    let held = cache(&w, id).unwrap();
    assert!(saved.ticks_left - held.ticks_left <= 1);
    assert_eq!(held.items, saved.items);
    assert_eq!(told_cache(&out, again).len(), 1, "told on joining");
}

#[test]
fn nobody_else_is_told_of_it_or_can_take_it() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    let other = w.join_as("Other", t(FIELD.0, FIELD.1));
    w.step(1);
    let other_id = w.world.player_for(other).unwrap();
    w.world.knock_out(id);
    recover(&mut w, other);
    let out = w.beats(3);
    assert!(told_cache(&out, other).is_empty());
    assert_eq!(told_cache(&out, c).len(), 1);
    assert!(carried(&w, other_id).is_empty());
    assert!(cache(&w, id).is_some());
}

#[test]
fn the_cache_is_part_of_the_digest() {
    let build = |die: bool| {
        let mut w = world();
        let (_, id) = carrier(&mut w);
        if die {
            w.world.knock_out(id);
        }
        w.step(1);
        let me = &w.world.players[&id];
        (w.digest(), me.cache.is_some())
    };
    assert_eq!(build(true), build(true));
    assert_ne!(build(true).0, build(false).0);
}

#[test]
fn die_is_a_dev_command_that_loses_the_fight_for_you() {
    let mut w = world();
    let (c, id) = carrier(&mut w);
    w.send(
        c,
        ClientMessage::Say {
            text: "::die".into(),
        },
    );
    w.step(1);
    assert_eq!(w.pos(c), t(CLINIC.0, CLINIC.1));
    assert!(cache(&w, id).is_some());
}

#[test]
fn the_haul_waits_fifteen_minutes() {
    assert_eq!(CACHE_TICKS, 15 * 60 * 10);
}

#[test]
fn what_nobody_fetched_is_held_for_sale_but_not_the_cash() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    w.world.knock_out(id);
    w.step(CACHE_TICKS + 1);
    assert_eq!(cache(&w, id), None);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 2)]);
    let saves = w.world.drain_saves();
    assert_eq!(saves.last().unwrap().snapshot().lost.len(), 1);
}

#[test]
fn held_things_are_sold_on_when_their_week_of_play_is_up() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    w.world.players.get_mut(&id).unwrap().lost = vec![LostStack {
        item: BONE,
        count: 2,
        ticks_left: 5,
    }];
    w.step(4);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 2)]);
    w.step(2);
    assert!(held_for_sale(&w, id).is_empty());
    let saves = w.world.drain_saves();
    assert!(saves.last().unwrap().snapshot().lost.is_empty());
}

fn bank_coins(w: &mut TestWorld, id: PlayerId, count: u32) {
    assert!(
        w.world
            .players
            .get_mut(&id)
            .unwrap()
            .bank
            .add(COIN, count, true)
    );
}

fn banked_coins(w: &TestWorld, id: PlayerId) -> u32 {
    let bank = w.world.bank(id);
    bank.iter()
        .filter(|s| s.item == COIN)
        .map(|s| s.count)
        .sum()
}

#[test]
fn the_clinic_bills_five_a_combat_level_from_the_bank() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    bank_coins(&mut w, id, 1000);
    w.world.knock_out(id);
    let out = w.step(1);
    // A new character is combat level 3.
    assert_eq!(banked_coins(&w, id), 985);
    assert!(said(&out).iter().any(|m| m.contains("15 Scrip")));
    let saves = w.world.drain_saves();
    assert!(audit(&saves).contains(&(COIN, -15, "clinic_bill")));
    assert_eq!(
        cache(&w, id).unwrap().items[1],
        stack(COIN, 50),
        "the bag is not billed"
    );
}

#[test]
fn a_tougher_character_is_billed_more() {
    let mut w = world();
    let (_, id) = carrier(&mut w);
    bank_coins(&mut w, id, 10_000);
    let me = w.world.players.get_mut(&id).unwrap();
    me.skills.fill(shared::xp::xp_for_level(99));
    w.world.knock_out(id);
    assert_eq!(banked_coins(&w, id), 10_000 - 5 * 113);
}

#[test]
fn the_bill_never_takes_more_than_there_is() {
    for had in [0, 4] {
        let mut w = world();
        let (_, id) = carrier(&mut w);
        if had > 0 {
            bank_coins(&mut w, id, had);
        }
        w.world.knock_out(id);
        assert_eq!(banked_coins(&w, id), 0);
        let billed: i64 = audit(&w.world.drain_saves())
            .iter()
            .filter(|a| a.2 == "clinic_bill")
            .map(|a| a.1)
            .sum();
        assert_eq!(billed, -i64::from(had));
    }
}

/// Someone at the counter with `coins` in the bag and two bones held for them, worth 1 each and so 3 to buy back.
fn customer(coins: u32) -> (TestWorld, ConnId, PlayerId) {
    let mut w = world();
    let c = w.join();
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let me = w.world.players.get_mut(&id).unwrap();
    me.lost = vec![LostStack {
        item: BONE,
        count: 2,
        ticks_left: 100_000,
    }];
    if coins > 0 {
        assert!(me.inventory.add(COIN, coins, true));
    }
    w.world.open_shop(id, COUNTER);
    w.step(1);
    w.world.drain_saves();
    (w, c, id)
}

fn buy_back(w: &mut TestWorld, c: ConnId, amount: u32) -> Vec<Outbound> {
    w.send(
        c,
        ClientMessage::Buy {
            slot: 0,
            item: BONE,
            amount,
        },
    );
    w.step(1)
}

#[test]
fn the_counter_shows_you_your_own_things() {
    let mut w = world();
    let c = w.join();
    let other = w.join_as("Other", t(FIELD.0, FIELD.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let other_id = w.world.player_for(other).unwrap();
    w.world.players.get_mut(&id).unwrap().lost = vec![LostStack {
        item: BONE,
        count: 2,
        ticks_left: 100_000,
    }];
    w.world.open_shop(id, COUNTER);
    w.world.open_shop(other_id, COUNTER);
    let out = w.step(1);
    let shown = |conn: ConnId| {
        out.iter()
            .find_map(|o| match &o.msg {
                ServerMessage::ShopOpened { items, .. } if o.conn == conn => Some(items.len()),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!((shown(c), shown(other)), (1, 0));
    buy_back(&mut w, other, 1);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 2)]);
}

#[test]
fn buying_back_costs_three_times_the_value() {
    let (mut w, c, id) = customer(10);
    let out = buy_back(&mut w, c, 1);
    assert_eq!(carried(&w, id), vec![(COIN, 7), (BONE, 1)]);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 1)]);
    let saves = w.world.drain_saves();
    assert_eq!(
        audit(&saves),
        vec![(BONE, 1, "buy_back"), (COIN, -3, "buy_back")]
    );
    assert_eq!(
        saves[0].snapshot().lost[0].count,
        1,
        "one save has both sides"
    );
    assert!(
        out.iter()
            .any(|o| matches!(&o.msg, ServerMessage::Shop { items } if items[0].count == 1))
    );
}

#[test]
fn buying_back_stops_at_what_you_can_pay() {
    let (mut w, c, id) = customer(5);
    let out = buy_back(&mut w, c, u32::MAX);
    assert_eq!(carried(&w, id), vec![(COIN, 2), (BONE, 1)]);
    assert!(said(&out).iter().any(|m| m.contains("afford")));
    let out = buy_back(&mut w, c, 1);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 1)]);
    assert!(said(&out).iter().any(|m| m.contains("afford")));
}

#[test]
fn buying_back_with_a_full_bag_changes_nothing() {
    let (mut w, c, id) = customer(100);
    let me = w.world.players.get_mut(&id).unwrap();
    assert!(me.inventory.add(CLUB, 27, false));
    buy_back(&mut w, c, 1);
    assert_eq!(held_for_sale(&w, id), vec![(BONE, 2)]);
    assert!(carried(&w, id).contains(&(COIN, 100)));
}

#[test]
fn a_counter_buys_nothing() {
    let (mut w, c, id) = customer(0);
    let me = w.world.players.get_mut(&id).unwrap();
    assert!(me.inventory.add(BONE, 1, false));
    w.send(
        c,
        ClientMessage::Sell {
            slot: 0,
            item: BONE,
            amount: 1,
        },
    );
    let out = w.step(1);
    assert_eq!(carried(&w, id), vec![(BONE, 1)]);
    assert!(said(&out).iter().any(|m| m.contains("only sell")));
}

#[test]
fn what_falls_in_a_groups_own_place_waits_at_its_door() {
    let mut w = world();
    let door = t(35, 40);
    w.world.cfg.instances = vec![shared::instances::Instance {
        key: "instance.den".into(),
        min: [38, 28],
        max: [46, 36],
        level: 0,
        entry: [FIELD.0, FIELD.1],
        door: (door.x, door.y, door.plane),
        most: 5,
    }];
    let c = w.join_carrying(door, &[(0, BONE, 1), (1, COIN, 50)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let went = w.world.enter_instance(id, "instance.den", &mut Vec::new());
    assert_eq!(went, "ok");
    w.world.knock_out(id);
    w.step(3);
    assert_eq!(w.pos(c), t(CLINIC.0, CLINIC.1));
    let left = cache(&w, id).unwrap();
    assert_eq!(left.position, door, "not in a copy that is gone by now");
    assert_eq!(left.items, [stack(BONE, 1), stack(COIN, 50)]);
    // And it can be fetched there.
    w.tele(c, door.x, door.y);
    w.send(c, ClientMessage::RecoverCache { run: true });
    w.step(5);
    assert!(cache(&w, id).is_none());
    assert_eq!(carried(&w, id).len(), 2);
}
