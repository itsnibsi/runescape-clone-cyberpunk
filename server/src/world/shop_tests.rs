#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc};
use super::*;
use crate::harness::TestWorld;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::inventory::{MAX_STACK, SlotItem};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::shop::{CLEAR_BEATS, RESTOCK_BEATS, SHOP_SLOTS};

const SCRAP: u32 = 11;
/// The shipped `item.scrip`: the shop scripts name the money by key.
const SCRIP: u32 = 3;
const HAT: u32 = 14;
const RATION: u32 = 15;
const TIN: u32 = 16;
const KEEPSAKE: u32 = 17;
const WIRE: u32 = 18;
const STALL: u32 = 1;
const BEL: u32 = 1;
const ALL: u32 = u32::MAX;
const RESTOCK_TICKS: u64 = RESTOCK_BEATS as u64 * TICKS_PER_BEAT;
const CLEAR_TICKS: u64 = CLEAR_BEATS as u64 * TICKS_PER_BEAT;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// Bel on (34, 32), keeping a stall with these lines.
fn world_stocking(lines: Vec<(u32, u32)>) -> TestWorld {
    world_timed(lines, None)
}

/// The same, restocking and clearing after `(restock, clear)` beats instead of the usual.
fn world_timed(lines: Vec<(u32, u32)>, times: Option<(u32, u32)>) -> TestWorld {
    let item = |name: &str, stackable, value, tradeable| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear: None,
        value,
        tradeable,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Bel".into(),
            pos: t(34, 32),
            size: 1,
            options: vec!["Trade".into(), "Talk to".into()],
            life: NpcLife {
                shop: Some(STALL),
                ..NpcLife::default()
            },
        }],
        items: [
            (SCRAP, item("scrap_steel", false, 4, true)),
            (SCRIP, item("scrip", true, 1, true)),
            (HAT, item("hard_hat", false, 14, true)),
            (RATION, item("ration_bar", false, 5, true)),
            (TIN, item("tin", false, 1, true)),
            (KEEPSAKE, item("keepsake", false, 9, false)),
            (WIRE, item("wire", true, 2, true)),
        ]
        .into(),
        shops: [(STALL, lines)].into(),
        shop_times: times.map(|t| (STALL, t)).into_iter().collect(),
        currency: SCRIP,
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

fn world() -> TestWorld {
    world_stocking(vec![(HAT, 3), (RATION, 10)])
}

fn send(w: &mut TestWorld, c: ConnId, msg: ClientMessage) -> Vec<Outbound> {
    w.send(c, msg);
    w.step(1)
}

fn give(w: &mut TestWorld, c: ConnId, what: &str) {
    send(
        w,
        c,
        ClientMessage::Say {
            text: format!("::item {what}"),
        },
    );
}

/// A player beside Bel who has been given each of `items`.
fn joined(w: &mut TestWorld, items: &[&str]) -> ConnId {
    let c = w.join_as("Buyer", t(33, 32));
    w.step(1);
    for what in items {
        give(w, c, what);
    }
    w.world.drain_saves();
    c
}

fn open(w: &mut TestWorld, c: ConnId) -> Vec<Outbound> {
    send(
        w,
        c,
        ClientMessage::InteractNpc {
            entity: BEL,
            option: 0,
            run: false,
        },
    )
}

/// The same, with the shop already open.
fn trading(w: &mut TestWorld, items: &[&str]) -> ConnId {
    let c = joined(w, items);
    open(w, c);
    c
}

fn buy(w: &mut TestWorld, c: ConnId, slot: u8, item: u32, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::Buy { slot, item, amount })
}

fn sell(w: &mut TestWorld, c: ConnId, slot: u8, item: u32, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::Sell { slot, item, amount })
}

fn carried(w: &TestWorld, c: ConnId, item: u32) -> u32 {
    let id = w.world.player_for(c).unwrap();
    let held = w.world.inventory(id);
    held.iter()
        .filter(|s| s.item == item)
        .map(|s| s.count)
        .sum()
}

/// `(item, count)` along the shelf.
fn shelf(w: &TestWorld) -> Vec<(u32, u32)> {
    w.world
        .shelf(STALL)
        .iter()
        .map(|s| (s.item, s.count))
        .collect()
}

fn told(out: &[Outbound], c: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn shop_messages(out: &[Outbound], c: ConnId) -> Vec<ServerMessage> {
    out.iter()
        .filter(|o| o.conn == c)
        .map(|o| o.msg.clone())
        .filter(|m| {
            matches!(
                m,
                ServerMessage::ShopOpened { .. }
                    | ServerMessage::Shop { .. }
                    | ServerMessage::ShopClosed
            )
        })
        .collect()
}

fn audit(w: &mut TestWorld) -> Vec<(u32, i64, &'static str)> {
    let saves = w.world.drain_saves();
    saves
        .iter()
        .flat_map(|s| &s.audit)
        .map(|a| (a.item, a.count, a.reason))
        .collect()
}

#[test]
fn trading_opens_the_shop_with_its_own_lines() {
    let mut w = world();
    let c = joined(&mut w, &[]);
    let items = vec![
        SlotItem {
            slot: 0,
            item: HAT,
            count: 3,
        },
        SlotItem {
            slot: 1,
            item: RATION,
            count: 10,
        },
    ];
    assert_eq!(
        shop_messages(&open(&mut w, c), c),
        [ServerMessage::ShopOpened { shop: STALL, items }]
    );
    assert_eq!(shop_messages(&w.step(3), c), [], "told once");
}

#[test]
fn selling_pays_half_and_puts_the_goods_on_the_shelf() {
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 3"]);
    let out = sell(&mut w, c, 0, SCRAP, 1);
    assert_eq!((carried(&w, c, SCRAP), carried(&w, c, SCRIP)), (2, 2));
    assert_eq!(shelf(&w), [(HAT, 3), (RATION, 10), (SCRAP, 1)]);
    assert_eq!(shop_messages(&out, c).len(), 1);
    assert_eq!(
        audit(&mut w),
        [(SCRAP, -1, "shop_sell"), (SCRIP, 2, "shop_sell")]
    );
    // More than there is sells what there is, starting with the slot clicked.
    sell(&mut w, c, 2, SCRAP, 5);
    assert_eq!((carried(&w, c, SCRAP), carried(&w, c, SCRIP)), (0, 6));
    assert_eq!(shelf(&w)[2], (SCRAP, 3));
}

#[test]
fn buying_costs_the_value_and_a_sold_out_line_stays_listed() {
    let mut w = world();
    let c = trading(&mut w, &["scrip 100"]);
    buy(&mut w, c, 0, HAT, 1);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (1, 86));
    assert_eq!(
        audit(&mut w),
        [(HAT, 1, "shop_buy"), (SCRIP, -14, "shop_buy")]
    );
    let out = buy(&mut w, c, 0, HAT, 5);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (3, 58));
    assert_eq!(told(&out, c), ["Bel has none left."]);
    assert_eq!(shelf(&w)[0], (HAT, 0));
    let out = buy(&mut w, c, 0, HAT, ALL);
    assert_eq!(told(&out, c), ["Bel has none left."]);
    assert_eq!(carried(&w, c, SCRIP), 58);
}

#[test]
fn too_little_scrip_buys_what_it_can() {
    let mut w = world();
    let c = trading(&mut w, &["scrip 30"]);
    let out = buy(&mut w, c, 0, HAT, ALL);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (2, 2));
    assert_eq!(told(&out, c), ["You can't afford that."]);
}

#[test]
fn buying_all_of_something_affordable_says_nothing() {
    let mut w = world();
    let c = trading(&mut w, &["scrip 100"]);
    assert_eq!(told(&buy(&mut w, c, 0, HAT, ALL), c), Vec::<String>::new());
    assert_eq!(carried(&w, c, HAT), 3);
}

#[test]
fn a_full_inventory_buys_nothing_unless_paying_frees_a_slot() {
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 27", "scrip 100"]);
    let out = buy(&mut w, c, 0, HAT, 1);
    assert_eq!(told(&out, c), ["Your inventory is full."]);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (0, 100));
    assert_eq!(shelf(&w)[0], (HAT, 3));

    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 27", "scrip 14"]);
    buy(&mut w, c, 0, HAT, 1);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (1, 0));
}

#[test]
fn room_limits_how_many_are_bought() {
    // One slot free, and a second once all the Scrip is spent.
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 26", "scrip 28"]);
    buy(&mut w, c, 0, HAT, 2);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (2, 0));

    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 26", "scrip 100"]);
    let out = buy(&mut w, c, 0, HAT, 2);
    assert_eq!((carried(&w, c, HAT), carried(&w, c, SCRIP)), (1, 86));
    assert_eq!(told(&out, c), ["Your inventory is full."]);
}

#[test]
fn the_pay_takes_the_slot_the_goods_left() {
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 28"]);
    sell(&mut w, c, 0, SCRAP, 1);
    assert_eq!((carried(&w, c, SCRAP), carried(&w, c, SCRIP)), (27, 2));
}

#[test]
fn part_of_a_stack_cannot_be_sold_with_nowhere_to_put_the_pay() {
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 27", "wire 10"]);
    let out = sell(&mut w, c, 27, WIRE, 1);
    assert_eq!(told(&out, c), ["Your inventory is full."]);
    assert_eq!((carried(&w, c, WIRE), carried(&w, c, SCRIP)), (10, 0));
    assert_eq!(audit(&mut w), []);
    sell(&mut w, c, 27, WIRE, ALL);
    assert_eq!((carried(&w, c, WIRE), carried(&w, c, SCRIP)), (0, 10));
}

#[test]
fn pay_stops_at_the_most_scrip_one_can_carry() {
    let mut w = world();
    let most = format!("scrip {}", MAX_STACK - 3);
    let c = trading(&mut w, &[&most, "scrap_steel 5"]);
    let out = sell(&mut w, c, 1, SCRAP, ALL);
    assert_eq!(told(&out, c), ["You can't carry any more Scrip."]);
    assert_eq!(
        (carried(&w, c, SCRAP), carried(&w, c, SCRIP)),
        (4, MAX_STACK - 1)
    );
}

#[test]
fn some_things_cannot_be_sold() {
    let mut w = world();
    let c = trading(&mut w, &["tin", "keepsake", "scrip 5"]);
    for (slot, item, why) in [
        (0, TIN, "Bel won't pay for that."),
        (1, KEEPSAKE, "Bel won't buy that."),
        (2, SCRIP, "Bel won't buy that."),
    ] {
        assert_eq!(told(&sell(&mut w, c, slot, item, 1), c), [why]);
    }
    assert_eq!(audit(&mut w), []);
    assert_eq!(shelf(&w).len(), 2);
}

#[test]
fn something_the_content_no_longer_has_is_refused() {
    let mut w = world();
    let c = w.join_carrying(t(33, 32), &[(0, 999, 1)]);
    w.step(1);
    open(&mut w, c);
    let out = sell(&mut w, c, 0, 999, 1);
    assert_eq!(told(&out, c), ["Bel won't buy that."]);
    assert_eq!(carried(&w, c, 999), 1);
}

#[test]
fn a_full_shelf_takes_only_more_of_what_it_has() {
    let mut lines: Vec<(u32, u32)> = (100..100 + SHOP_SLOTS as u32 - 1)
        .map(|item| (item, 1))
        .collect();
    lines.push((RATION, 1));
    let mut w = world_stocking(lines);
    let c = trading(&mut w, &["scrap_steel", "ration_bar"]);
    let out = sell(&mut w, c, 0, SCRAP, 1);
    assert_eq!(told(&out, c), ["Bel has no room for that."]);
    assert_eq!(carried(&w, c, SCRAP), 1);
    sell(&mut w, c, 1, RATION, 1);
    assert_eq!(carried(&w, c, SCRIP), 2);
}

#[test]
fn nothing_is_traded_unless_open_and_named_right() {
    let mut w = world();
    let c = joined(&mut w, &["scrip 100", "scrap_steel"]);
    buy(&mut w, c, 0, HAT, 1);
    sell(&mut w, c, 1, SCRAP, 1);
    assert_eq!((carried(&w, c, SCRIP), carried(&w, c, SCRAP)), (100, 1));

    open(&mut w, c);
    for msg in [
        ClientMessage::Buy {
            slot: 0,
            item: RATION,
            amount: 1,
        },
        ClientMessage::Buy {
            slot: 200,
            item: HAT,
            amount: 1,
        },
        ClientMessage::Buy {
            slot: 0,
            item: HAT,
            amount: 0,
        },
        ClientMessage::Sell {
            slot: 1,
            item: HAT,
            amount: 1,
        },
        ClientMessage::Sell {
            slot: 200,
            item: SCRAP,
            amount: 1,
        },
        ClientMessage::Sell {
            slot: 1,
            item: SCRAP,
            amount: 0,
        },
    ] {
        send(&mut w, c, msg);
    }
    assert_eq!((carried(&w, c, SCRIP), carried(&w, c, SCRAP)), (100, 1));
    assert_eq!(shelf(&w), [(HAT, 3), (RATION, 10)]);
    assert_eq!(audit(&mut w), []);
}

#[test]
fn walking_away_closes_the_shop_and_closing_it_is_silent() {
    let mut w = world();
    let c = trading(&mut w, &["scrip 100"]);
    let out = send(
        &mut w,
        c,
        ClientMessage::WalkTo {
            x: 30,
            y: 32,
            run: false,
        },
    );
    assert_eq!(shop_messages(&out, c), [ServerMessage::ShopClosed]);
    buy(&mut w, c, 0, HAT, 1);
    assert_eq!(carried(&w, c, HAT), 0);

    let mut w = world();
    let c = trading(&mut w, &["scrip 100"]);
    let out = send(&mut w, c, ClientMessage::ShopClose);
    assert_eq!(shop_messages(&out, c), []);
    buy(&mut w, c, 0, HAT, 1);
    assert_eq!(carried(&w, c, HAT), 0);
}

#[test]
fn own_lines_come_back_one_at_a_time() {
    let mut w = world();
    let c = trading(&mut w, &["scrip 100"]);
    buy(&mut w, c, 0, HAT, 2);
    w.step(RESTOCK_TICKS as u32 - 1);
    assert_eq!(shelf(&w)[0], (HAT, 1));
    let out = w.step(1);
    assert_eq!(shelf(&w)[0], (HAT, 2));
    assert_eq!(shop_messages(&out, c).len(), 1, "those looking are told");
    w.step(RESTOCK_TICKS as u32);
    assert_eq!(shelf(&w)[0], (HAT, 3));
    w.step(RESTOCK_TICKS as u32 * 2);
    assert_eq!(shelf(&w)[0], (HAT, 3), "and no further");
}

#[test]
fn what_was_sold_clears_away_one_at_a_time() {
    let mut w = world();
    let c = trading(&mut w, &["scrap_steel 2", "hard_hat"]);
    sell(&mut w, c, 0, SCRAP, 2);
    sell(&mut w, c, 2, HAT, 1);
    assert_eq!(shelf(&w), [(HAT, 4), (RATION, 10), (SCRAP, 2)]);
    w.world.drain_audit();
    w.step(CLEAR_TICKS as u32 - 2);
    assert_eq!(shelf(&w)[2], (SCRAP, 2));
    w.step(2);
    assert_eq!(shelf(&w), [(HAT, 3), (RATION, 10), (SCRAP, 1)]);
    w.step(CLEAR_TICKS as u32);
    assert_eq!(shelf(&w), [(HAT, 3), (RATION, 10)]);
    let cleared: Vec<(u32, i64, Option<i64>, &str)> = w
        .world
        .drain_audit()
        .iter()
        .map(|a| (a.item, a.count, a.character_id, a.reason))
        .collect();
    assert_eq!(
        cleared,
        [
            (SCRAP, -1, None, "shop_clear"),
            (HAT, -1, None, "shop_clear"),
            (SCRAP, -1, None, "shop_clear"),
        ]
    );
}

#[test]
fn only_one_of_two_gets_the_last_one() {
    let mut w = world_stocking(vec![(HAT, 1)]);
    let a = trading(&mut w, &["scrip 100"]);
    let b = trading(&mut w, &["scrip 100"]);
    let wanted = ClientMessage::Buy {
        slot: 0,
        item: HAT,
        amount: 1,
    };
    w.send(a, wanted.clone());
    w.send(b, wanted);
    let out = w.step(1);
    assert_eq!(carried(&w, a, HAT) + carried(&w, b, HAT), 1);
    assert_eq!(carried(&w, a, SCRIP) + carried(&w, b, SCRIP), 186);
    assert_eq!(told(&out, b), ["Bel has none left."]);
    for c in [a, b] {
        assert_eq!(shop_messages(&out, c).len(), 1);
    }
}

#[test]
fn a_shop_may_have_its_own_restock_and_clearing_times() {
    let mut w = world_timed(vec![(HAT, 1)], Some((2, 3)));
    let c = trading(&mut w, &["scrip 100", "scrap_steel"]);
    buy(&mut w, c, 0, HAT, 1);
    let slot = slot_of(&w, c, SCRAP);
    sell(&mut w, c, slot, SCRAP, 1);
    // Sold one tick after the hat was bought: the hat is due 12 ticks after its sale, the scrap 18 after its own.
    w.step(10);
    assert_eq!(
        shelf(&w),
        [(HAT, 0), (SCRAP, 1)],
        "a sold-out line waits at none"
    );
    w.step(1);
    assert_eq!(shelf(&w), [(HAT, 1), (SCRAP, 1)]);
    w.step(7);
    assert_eq!(shelf(&w), [(HAT, 1)]);
}

fn slot_of(w: &TestWorld, c: ConnId, item: u32) -> u8 {
    let id = w.world.player_for(c).unwrap();
    let held = w.world.inventory(id);
    held.iter().find(|s| s.item == item).unwrap().slot
}
