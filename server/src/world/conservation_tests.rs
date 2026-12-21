//! Thousands of random item moves in a row: whatever the order, nothing is made and nothing goes missing.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::demo::open_map;
use super::scene::{ItemInfo, Scene};
use super::*;
use crate::harness::TestWorld;
use shared::equipment::GearSlot;
use shared::protocol::ClientMessage;
use std::collections::BTreeMap;

const BONE: u32 = 100;
const COIN: u32 = 101;
const CLUB: u32 = 102;

fn item(stackable: bool, wear: Option<GearSlot>) -> ItemInfo {
    ItemInfo {
        name: "thing".into(),
        stackable,
        weight_g: 100,
        wear,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    }
}

fn everything(w: &TestWorld, id: PlayerId) -> BTreeMap<u32, u64> {
    let p = &w.world.players[&id];
    let mut stacks: Vec<(u32, u32)> = [&p.inventory, &p.worn, &p.bank]
        .iter()
        .flat_map(|c| c.items())
        .map(|s| (s.item, s.count))
        .collect();
    let cached = p.cache.iter().flat_map(|c| &c.items);
    stacks.extend(cached.map(|s| (s.item, s.count)));
    // Coins are the currency nowhere here, so a second death's leftovers are all held for sale.
    stacks.extend(p.lost.iter().map(|s| (s.item, s.count)));
    stacks.extend(
        w.world
            .ground
            .values()
            .map(|l| (l.stack.item, l.stack.count)),
    );
    let mut total = BTreeMap::new();
    for (item, count) in stacks {
        *total.entry(item).or_insert(0) += u64::from(count);
    }
    total
}

#[test]
fn no_order_of_moves_makes_or_loses_an_item() {
    let scene = Scene {
        items: [
            (BONE, item(false, None)),
            (COIN, item(true, None)),
            (CLUB, item(false, Some(GearSlot::MainHand))),
        ]
        .into(),
        ..Scene::default()
    };
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let mut bag = vec![(0, COIN, 500), (1, CLUB, 1), (2, CLUB, 1)];
    bag.extend((3..28).map(|slot| (slot, BONE, 1)));
    let c = w.join_carrying(TileCoord::new(40, 32, 0), &bag);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let start = everything(&w, id);

    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut roll = |below: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % u64::from(below)) as u32
    };
    let mut out = Vec::new();
    for turn in 0..20_000 {
        let slot = roll(28) as u8;
        let amount = [1, 2, 7, 499, u32::MAX][roll(5) as usize];
        let kind = roll(12);
        w.world.players.get_mut(&id).unwrap().bank_open = true;
        match kind {
            0 => w.world.drop_item(id, slot),
            1 | 2 => {
                let lying: Vec<u32> = w.world.ground.keys().copied().collect();
                if !lying.is_empty() {
                    let at = lying[roll(lying.len() as u32) as usize];
                    let position = w.world.ground[&at].position;
                    w.world.players.get_mut(&id).unwrap().pos = position;
                    w.world.pick_up(id, at, &mut out);
                }
            }
            3 => w.world.equip(id, slot),
            4 => w.world.unequip(id, GearSlot::MainHand as u8, &mut out),
            5 => w
                .world
                .bank_intent(id, &ClientMessage::Deposit { slot, amount }, &mut out),
            6 => w.world.bank_intent(
                id,
                &ClientMessage::DepositAll { worn: roll(2) == 0 },
                &mut out,
            ),
            7 | 8 => {
                let held = w.world.players[&id].bank.items();
                if !held.is_empty() {
                    let s = held[roll(held.len() as u32) as usize];
                    let msg = if kind == 7 {
                        ClientMessage::Withdraw {
                            slot: s.slot,
                            item: s.item,
                            amount,
                        }
                    } else {
                        ClientMessage::BankEquip {
                            slot: s.slot,
                            item: s.item,
                        }
                    };
                    w.world.bank_intent(id, &msg, &mut out);
                }
            }
            9 => w.world.move_item(id, slot, roll(28) as u8),
            10 => w.world.knock_out(id),
            _ => w.world.recover_cache(id, &mut out),
        }
        assert_eq!(
            everything(&w, id),
            start,
            "after move {turn}, of kind {kind}"
        );
        out.clear();
    }
}
