#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals and slot indices"
)]
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc};
use super::trade::TRADE_REACH;
use super::*;
use crate::harness::{TestWorld, gear_slot};
use crate::persist::{Persistence, SaveRequest, SqliteStore};
use shared::coords::TileCoord;
use shared::inventory::{MAX_STACK, SlotItem};
use shared::protocol::{ClientMessage, ServerMessage, TradeStage};
use shared::social::INVITE_TICKS;
use std::collections::BTreeMap;

pub(super) const SCRAP: u32 = 11;
pub(super) const SCRIP: u32 = 12;
const KEEPSAKE: u32 = 13;
const HAT: u32 = 14;
const FISH: u32 = 15;
const ALL: u32 = u32::MAX;
/// The id of the one creature in the world, which stands far off.
const DOG: u32 = 1;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

pub(super) fn world() -> TestWorld {
    let item = |name: &str, stackable, tradeable, wear, heal| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear,
        value: 3,
        tradeable,
        gear: None,
        heal,
        implant: None,
        charge: 0,
    };
    let scene = Scene {
        items: [
            (SCRAP, item("scrap_steel", false, true, None, 0)),
            (SCRIP, item("scrip", true, true, None, 0)),
            (KEEPSAKE, item("keepsake", false, false, None, 0)),
            (
                HAT,
                item("hard_hat", false, true, Some(gear_slot("head")), 0),
            ),
            (FISH, item("fish", false, true, None, 5)),
        ]
        .into(),
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Dog".into(),
            pos: t(60, 60),
            size: 1,
            options: Vec::new(),
            life: NpcLife::default(),
        }],
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

/// Someone on row 32 at `x`, carrying `(slot, item, count)`.
pub(super) fn person(w: &mut TestWorld, name: &str, x: i32, items: &[(u8, u32, u32)]) -> ConnId {
    let c = w.join_with(name, t(x, 32), |p| {
        p.inventory = items
            .iter()
            .map(|&(slot, item, count)| SlotItem { slot, item, count })
            .collect();
    });
    w.step(1);
    c
}

fn pid(w: &TestWorld, c: ConnId) -> PlayerId {
    w.world.player_for(c).expect("has a player")
}

pub(super) fn send(w: &mut TestWorld, c: ConnId, msg: ClientMessage) -> Vec<Outbound> {
    w.send(c, msg);
    w.step(1)
}

pub(super) fn ask(w: &mut TestWorld, from: ConnId, to: ConnId) -> Vec<Outbound> {
    let entity = pid(w, to).0;
    send(w, from, ClientMessage::TradeRequest { entity })
}

/// Two people side by side with a trade open between them.
fn trading(a: &[(u8, u32, u32)], b: &[(u8, u32, u32)]) -> (TestWorld, ConnId, ConnId) {
    let mut w = world();
    let ann = person(&mut w, "Ann", 30, a);
    let bo = person(&mut w, "Bo", 31, b);
    ask(&mut w, ann, bo);
    let out = ask(&mut w, bo, ann);
    assert!(
        view(&out, ann).is_some() && view(&out, bo).is_some(),
        "open"
    );
    w.world.drain_saves();
    w.world.drain_audit();
    (w, ann, bo)
}

/// What one side was last shown.
#[derive(Clone, Debug, PartialEq)]
struct View {
    revision: u32,
    stage: TradeStage,
    mine: Vec<(u8, u32, u32)>,
    theirs: Vec<(u8, u32, u32)>,
    marked: Vec<u8>,
    accepted: bool,
    they_accepted: bool,
}

fn tuples(items: &[SlotItem]) -> Vec<(u8, u32, u32)> {
    items.iter().map(|s| (s.slot, s.item, s.count)).collect()
}

fn view(out: &[Outbound], c: ConnId) -> Option<View> {
    let mut found = None;
    for o in out.iter().filter(|o| o.conn == c) {
        if let ServerMessage::Trade {
            revision,
            stage,
            mine,
            theirs,
            marked,
            accepted,
            they_accepted,
            ..
        } = &o.msg
        {
            found = Some(View {
                revision: *revision,
                stage: *stage,
                mine: tuples(mine),
                theirs: tuples(theirs),
                marked: marked.clone(),
                accepted: *accepted,
                they_accepted: *they_accepted,
            });
        }
    }
    found
}

fn closed(out: &[Outbound], c: ConnId) -> Option<bool> {
    out.iter()
        .filter(|o| o.conn == c)
        .find_map(|o| match o.msg {
            ServerMessage::TradeClosed { done } => Some(done),
            _ => None,
        })
}

fn told(out: &[Outbound], c: ConnId) -> String {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn inv(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    tuples(&w.world.inventory(pid(w, c)))
}

fn offer(w: &mut TestWorld, c: ConnId, slot: u8, item: u32, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::TradeOffer { slot, item, amount })
}

fn withdraw(w: &mut TestWorld, c: ConnId, slot: u8, item: u32, amount: u32) -> Vec<Outbound> {
    send(w, c, ClientMessage::TradeWithdraw { slot, item, amount })
}

fn revision(w: &TestWorld) -> u32 {
    w.world.trade_revision().expect("a trade is open")
}

fn accept(w: &mut TestWorld, c: ConnId) -> Vec<Outbound> {
    let revision = revision(w);
    send(w, c, ClientMessage::TradeAccept { revision })
}

/// Both accept the screen that is up.
fn both_accept(w: &mut TestWorld, a: ConnId, b: ConnId) -> Vec<Outbound> {
    let mut out = accept(w, a);
    out.extend(accept(w, b));
    out
}

/// The offer screen, then the last look.
fn finish(w: &mut TestWorld, a: ConnId, b: ConnId) -> Vec<Outbound> {
    let mut out = both_accept(w, a, b);
    out.extend(both_accept(w, a, b));
    out
}

fn totals(lists: &[Vec<(u8, u32, u32)>]) -> BTreeMap<u32, u64> {
    let mut total = BTreeMap::new();
    for &(_, item, count) in lists.iter().flatten() {
        *total.entry(item).or_insert(0) += u64::from(count);
    }
    total
}

#[test]
fn a_request_is_answered_by_asking_back_or_by_accept() {
    for by_command in [false, true] {
        let mut w = world();
        let ann = person(&mut w, "Ann", 30, &[]);
        let bo = person(&mut w, "Bo", 31, &[]);
        let out = ask(&mut w, ann, bo);
        assert!(told(&out, bo).contains("Ann wishes to trade"), "{out:?}");
        assert_eq!(view(&out, ann), None, "nothing is open yet");
        let out = if by_command {
            w.step(2);
            send(
                &mut w,
                bo,
                ClientMessage::Say {
                    text: "/accept".into(),
                },
            )
        } else {
            ask(&mut w, bo, ann)
        };
        for c in [ann, bo] {
            let shown = view(&out, c).expect("a window");
            assert_eq!(shown.stage, TradeStage::Offer);
            assert_eq!((shown.mine, shown.theirs), (vec![], vec![]));
        }
    }
}

#[test]
fn requests_that_are_refused() {
    let mut w = world();
    let ann = person(&mut w, "Ann", 30, &[]);
    let bo = person(&mut w, "Bo", 31, &[]);
    let far = person(&mut w, "Far", 30 + TRADE_REACH + 1, &[]);
    let near = person(&mut w, "Near", 30 + TRADE_REACH, &[]);
    let cy = person(&mut w, "Cy", 29, &[]);
    let refused = |w: &mut TestWorld, from, entity, why: &str| {
        w.step(3);
        let out = send(w, from, ClientMessage::TradeRequest { entity });
        assert!(
            told(&out, from).contains(why),
            "{why}: {}",
            told(&out, from)
        );
        assert!(w.world.trade_revision().is_none());
    };
    let (me, npc) = (pid(&w, ann).0, DOG);
    refused(&mut w, ann, me, "yourself");
    refused(&mut w, ann, npc, "can't trade with that");
    let id = pid(&w, far).0;
    refused(&mut w, ann, id, "closer");
    let id = pid(&w, near).0;
    w.step(3);
    let out = send(&mut w, ann, ClientMessage::TradeRequest { entity: id });
    assert!(told(&out, near).contains("wishes"), "at the edge of reach");

    let (bo_id, ann_id) = (pid(&w, bo), pid(&w, ann));
    w.world.players.get_mut(&bo_id).unwrap().riding = true;
    refused(&mut w, ann, bo_id.0, "right now");
    w.world.players.get_mut(&bo_id).unwrap().riding = false;
    w.world.players.get_mut(&bo_id).unwrap().bank_open = true;
    refused(&mut w, ann, bo_id.0, "busy");
    w.world.players.get_mut(&bo_id).unwrap().bank_open = false;
    w.world.players.get_mut(&ann_id).unwrap().shop = Some(1);
    refused(&mut w, ann, bo_id.0, "right now");
    w.world.players.get_mut(&ann_id).unwrap().shop = None;
    w.world
        .players
        .get_mut(&ann_id)
        .unwrap()
        .creature
        .last_fight = w.world.tick_count();
    refused(&mut w, ann, bo_id.0, "right now");
    w.step(60);
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = Some(bo_id.0);
    refused(&mut w, ann, bo_id.0, "right now");
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = None;

    // Three people: the third finds the other two busy.
    w.step(3);
    ask(&mut w, ann, bo);
    ask(&mut w, bo, ann);
    w.step(3);
    let out = ask(&mut w, cy, ann);
    assert!(told(&out, cy).contains("busy"), "{}", told(&out, cy));
    assert!(told(&out, ann).is_empty());
    w.step(3);
    let out = ask(&mut w, ann, cy);
    assert!(told(&out, ann).contains("Finish"), "{}", told(&out, ann));
}

#[test]
fn an_ignored_person_cannot_ask_and_requests_are_paced_and_lapse() {
    let mut w = world();
    let ann = person(&mut w, "Ann", 30, &[]);
    let bo = person(&mut w, "Bo", 31, &[]);
    let cy = person(&mut w, "Cy", 29, &[]);
    send(
        &mut w,
        bo,
        ClientMessage::Say {
            text: "/ignore Ann".into(),
        },
    );
    w.step(3);
    let out = ask(&mut w, ann, bo);
    assert!(
        told(&out, ann).contains("You ask"),
        "not told they are ignored"
    );
    assert!(told(&out, bo).is_empty());
    let out = ask(&mut w, bo, ann);
    assert!(view(&out, ann).is_none(), "nothing was pending");

    // Cy's request is pending with Ann: nobody else's lands, and it lapses.
    w.step(3);
    ask(&mut w, cy, bo);
    w.step(3);
    let out = ask(&mut w, cy, bo);
    assert!(told(&out, cy).contains("thinking"), "{}", told(&out, cy));
    let out = ask(&mut w, cy, bo);
    assert!(told(&out, cy).contains("too fast"), "{}", told(&out, cy));
    w.step(u32::try_from(INVITE_TICKS).unwrap());
    w.send(
        bo,
        ClientMessage::Say {
            text: "/accept".into(),
        },
    );
    let out = w.step(1);
    assert!(view(&out, bo).is_none(), "it has lapsed");
}

#[test]
fn a_trade_takes_two_screens_and_swaps_in_one_step_with_joint_saves() {
    let (mut w, ann, bo) = trading(
        &[(0, SCRAP, 1), (1, SCRAP, 1), (5, SCRIP, 100)],
        &[(2, HAT, 1)],
    );
    let out = offer(&mut w, ann, 0, SCRAP, ALL);
    assert_eq!(
        view(&out, bo).unwrap().theirs,
        [(0, SCRAP, 1), (1, SCRAP, 1)]
    );
    offer(&mut w, ann, 5, SCRIP, 40);
    let out = offer(&mut w, bo, 2, HAT, 1);
    assert_eq!(view(&out, ann).unwrap().theirs, [(2, HAT, 1)]);
    assert_eq!(inv(&w, ann).len(), 3, "offered things stay where they are");
    assert!(w.world.drain_saves().is_empty(), "offering saves nothing");

    let out = accept(&mut w, ann);
    assert!(view(&out, bo).unwrap().they_accepted);
    let out = accept(&mut w, bo);
    let shown = view(&out, ann).unwrap();
    assert_eq!(
        (shown.stage, shown.accepted, shown.they_accepted),
        (TradeStage::Confirm, false, false)
    );
    let out = accept(&mut w, ann);
    assert_eq!(closed(&out, ann), None);
    assert!(w.world.drain_saves().is_empty());
    let out = accept(&mut w, bo);
    assert_eq!(closed(&out, ann), Some(true));
    assert_eq!(closed(&out, bo), Some(true));
    assert_eq!(inv(&w, ann), [(0, HAT, 1), (5, SCRIP, 60)]);
    assert_eq!(inv(&w, bo), [(0, SCRAP, 1), (1, SCRAP, 1), (2, SCRIP, 40)]);

    let saves = w.world.drain_saves();
    let (a, b) = (1, 2);
    assert_eq!(saves.len(), 2);
    assert_eq!(
        saves
            .iter()
            .map(|s| (s.character_id, s.with))
            .collect::<Vec<_>>(),
        [(a, Some(b)), (b, Some(a))]
    );
    let lines = |s: &SaveRequest| -> Vec<(u32, i64, &'static str)> {
        s.audit
            .iter()
            .map(|l| (l.item, l.count, l.reason))
            .collect()
    };
    assert_eq!(
        lines(&saves[0]),
        [
            (SCRAP, -2, "trade_give"),
            (SCRIP, -40, "trade_give"),
            (HAT, 1, "trade_receive")
        ]
    );
    assert_eq!(
        lines(&saves[1]),
        [
            (HAT, -1, "trade_give"),
            (SCRAP, 2, "trade_receive"),
            (SCRIP, 40, "trade_receive")
        ]
    );
    assert!(
        out.iter()
            .any(|o| o.conn == bo && matches!(o.msg, ServerMessage::Inventory { .. }))
    );
    assert!(w.world.trade_revision().is_none());
}

#[test]
fn any_change_of_an_offer_clears_both_acceptances_and_marks_what_was_taken_back() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 100), (1, SCRAP, 1)], &[(0, HAT, 1)]);
    offer(&mut w, ann, 0, SCRIP, 100);
    offer(&mut w, ann, 1, SCRAP, 1);
    let stale = revision(&w);
    let out = accept(&mut w, bo);
    assert!(view(&out, ann).unwrap().they_accepted);
    let out = withdraw(&mut w, ann, 0, SCRIP, 99);
    let seen = view(&out, bo).unwrap();
    assert_eq!(seen.theirs, [(0, SCRIP, 1), (1, SCRAP, 1)]);
    assert_eq!((seen.accepted, seen.they_accepted), (false, false));
    assert_eq!(seen.marked, [0], "lowered after an acceptance");
    let out = withdraw(&mut w, ann, 1, SCRAP, ALL);
    assert_eq!(view(&out, bo).unwrap().marked, [0, 1], "and taken back");
    // An acceptance of what was there before does not count.
    let out = send(&mut w, bo, ClientMessage::TradeAccept { revision: stale });
    assert!(view(&out, ann).is_none(), "{out:?}");
    let out = accept(&mut w, bo);
    assert!(view(&out, bo).unwrap().accepted);
    assert_eq!(view(&out, bo).unwrap().marked, Vec::<u8>::new(), "seen now");

    // On the last look, the accepted side cannot change its offer by message, but the pack can: then back to the start.
    accept(&mut w, ann);
    assert_eq!(w.world.trade_stage(), Some(TradeStage::Confirm));
    accept(&mut w, bo);
    let out = offer(&mut w, ann, 1, SCRAP, 1);
    assert!(
        view(&out, ann).is_none(),
        "the last look is not for changes"
    );
    let out = withdraw(&mut w, ann, 0, SCRIP, 1);
    assert!(view(&out, ann).is_none());
    let out = send(&mut w, ann, ClientMessage::DropItem { slot: 0 });
    assert_eq!(w.world.trade_stage(), Some(TradeStage::Offer), "{out:?}");
    assert_eq!(closed(&out, ann), None);
}

#[test]
fn adding_to_an_offer_clears_acceptances_too() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[]);
    offer(&mut w, ann, 0, SCRIP, 1);
    accept(&mut w, bo);
    let out = offer(&mut w, ann, 0, SCRIP, 1);
    let seen = view(&out, bo).unwrap();
    assert!(!seen.accepted && !seen.they_accepted);
    assert_eq!(seen.theirs, [(0, SCRIP, 2)]);
    assert_eq!(seen.marked, [0]);
}

/// Every way a trade can end early. None moves anything, and nothing is saved for it.
#[test]
fn every_way_a_trade_ends_early_leaves_both_packs_as_they_were() {
    type End = fn(&mut TestWorld, ConnId, ConnId) -> Vec<Outbound>;
    let ends: [(&str, End); 10] = [
        ("a cancels", |w, a, _| {
            send(w, a, ClientMessage::TradeDecline)
        }),
        ("b cancels", |w, _, b| {
            send(w, b, ClientMessage::TradeDecline)
        }),
        ("b types /decline", |w, _, b| {
            w.step(2);
            send(
                w,
                b,
                ClientMessage::Say {
                    text: "/decline".into(),
                },
            )
        }),
        ("walking away", |w, _, b| {
            w.walk(b, 30 + TRADE_REACH + 3, 32, false);
            w.step(60)
        }),
        ("a jump", |w, _, b| {
            w.tele(b, 30, 50);
            w.step(1)
        }),
        ("a blow", |w, a, _| {
            let id = pid(w, a);
            w.world.players.get_mut(&id).unwrap().creature.last_fight = w.world.tick_count() + 1;
            w.step(1)
        }),
        ("being gone for", |w, _, b| {
            let id = pid(w, b);
            w.world.npcs.get_mut(&DOG).unwrap().creature.target = Some(id.0);
            w.step(1)
        }),
        ("being knocked out", |w, a, _| {
            let id = pid(w, a);
            w.world.knock_out(id);
            w.step(1)
        }),
        ("riding off", |w, _, b| {
            let id = pid(w, b);
            w.world.players.get_mut(&id).unwrap().riding = true;
            w.step(1)
        }),
        ("opening the bank", |w, a, _| {
            let id = pid(w, a);
            w.world.players.get_mut(&id).unwrap().bank_open = true;
            w.step(1)
        }),
    ];
    for (what, end) in ends {
        let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[(0, HAT, 1)]);
        offer(&mut w, ann, 0, SCRIP, 100);
        offer(&mut w, bo, 0, HAT, 1);
        both_accept(&mut w, ann, bo);
        accept(&mut w, ann);
        let before = (inv(&w, ann), inv(&w, bo));
        let out = end(&mut w, ann, bo);
        assert_eq!(closed(&out, ann), Some(false), "{what}: {out:?}");
        assert_eq!(closed(&out, bo), Some(false), "{what}");
        assert!(w.world.trade_revision().is_none(), "{what}");
        // Falling takes the pack by its own rule, into the cache; nothing of it reaches the other.
        let after = (inv(&w, ann), inv(&w, bo));
        if what == "being knocked out" {
            assert_eq!(after, (Vec::new(), before.1), "{what}");
        } else {
            assert_eq!(after, before, "{what}");
        }
        assert!(
            w.world
                .drain_saves()
                .iter()
                .flat_map(|s| &s.audit)
                .all(|l| !l.reason.starts_with("trade")),
            "{what}"
        );
    }
}

#[test]
fn leaving_ends_the_trade_and_saves_what_they_had() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[(0, HAT, 1)]);
    offer(&mut w, ann, 0, SCRIP, 100);
    both_accept(&mut w, ann, bo);
    accept(&mut w, ann);
    w.leave(ann);
    let out = w.step(1);
    assert_eq!(closed(&out, bo), Some(false));
    assert_eq!(inv(&w, bo), [(0, HAT, 1)]);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(tuples(&saves[0].snapshot().inventory), [(0, SCRIP, 100)]);
}

#[test]
fn both_confirming_on_one_tick_swaps_once() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[(0, HAT, 1)]);
    offer(&mut w, ann, 0, SCRIP, 100);
    offer(&mut w, bo, 0, HAT, 1);
    let first = revision(&w);
    w.send(ann, ClientMessage::TradeAccept { revision: first });
    w.send(bo, ClientMessage::TradeAccept { revision: first });
    w.step(1);
    assert_eq!(w.world.trade_stage(), Some(TradeStage::Confirm));
    let second = revision(&w);
    assert_ne!(
        first, second,
        "a double click does not confirm the last look"
    );
    w.send(ann, ClientMessage::TradeAccept { revision: first });
    w.send(bo, ClientMessage::TradeAccept { revision: first });
    w.step(1);
    assert_eq!(w.world.trade_stage(), Some(TradeStage::Confirm));
    for c in [ann, bo, ann, bo] {
        w.send(c, ClientMessage::TradeAccept { revision: second });
    }
    let out = w.step(1);
    assert_eq!(closed(&out, ann), Some(true));
    assert_eq!(inv(&w, ann), [(0, HAT, 1)]);
    assert_eq!(inv(&w, bo), [(0, SCRIP, 100)]);
    assert_eq!(w.world.drain_saves().len(), 2, "once");
}

#[test]
fn a_disconnect_on_the_confirm_tick_is_all_or_nothing() {
    for leave_first in [true, false] {
        let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[(0, HAT, 1)]);
        offer(&mut w, ann, 0, SCRIP, 100);
        offer(&mut w, bo, 0, HAT, 1);
        both_accept(&mut w, ann, bo);
        accept(&mut w, ann);
        let revision = revision(&w);
        if leave_first {
            w.leave(ann);
        }
        w.send(bo, ClientMessage::TradeAccept { revision });
        if !leave_first {
            w.leave(ann);
        }
        let out = w.step(1);
        let saves = w.world.drain_saves();
        // The newest save of each character, as persistence keeps it.
        let newest: BTreeMap<i64, Vec<(u8, u32, u32)>> = saves
            .iter()
            .map(|s| (s.character_id, tuples(&s.snapshot().inventory)))
            .collect();
        if leave_first {
            assert_eq!(closed(&out, bo), Some(false));
            assert_eq!(inv(&w, bo), [(0, HAT, 1)]);
            assert_eq!(newest[&1], [(0, SCRIP, 100)]);
        } else {
            assert_eq!(closed(&out, bo), Some(true));
            assert_eq!(inv(&w, bo), [(0, SCRIP, 100)]);
            assert_eq!(newest[&1], [(0, HAT, 1)]);
            assert_eq!(newest[&2], [(0, SCRIP, 100)]);
        }
    }
}

#[test]
fn a_full_pack_on_either_side_stops_the_trade() {
    let full: Vec<(u8, u32, u32)> = (0..28).map(|s| (s, SCRAP, 1)).collect();
    for which in [0, 1] {
        let (a, b) = if which == 0 {
            (&full[..], &[(0, HAT, 1)][..])
        } else {
            (&[(0, HAT, 1)][..], &full[..])
        };
        let (mut w, ann, bo) = trading(a, b);
        let (giver, taker) = if which == 0 { (bo, ann) } else { (ann, bo) };
        offer(&mut w, giver, 0, HAT, 1);
        let out = accept(&mut w, taker);
        assert!(
            told(&out, taker).contains("no room"),
            "{}",
            told(&out, taker)
        );
        let out = accept(&mut w, giver);
        assert!(
            told(&out, giver).contains("no room"),
            "{}",
            told(&out, giver)
        );
        assert_eq!(w.world.trade_stage(), Some(TradeStage::Offer));
        // Giving something back makes room.
        offer(&mut w, taker, 27, SCRAP, 1);
        finish(&mut w, ann, bo);
        assert_eq!(inv(&w, taker).len(), 28, "swapped");
        assert_eq!(inv(&w, giver), [(0, SCRAP, 1)]);
    }
}

#[test]
fn a_stack_that_would_overflow_stops_the_trade() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 10)], &[(0, SCRIP, MAX_STACK - 9)]);
    offer(&mut w, ann, 0, SCRIP, 10);
    let out = finish(&mut w, ann, bo);
    assert_eq!(closed(&out, ann), None);
    assert!(told(&out, bo).contains("no room"));
    assert_eq!(inv(&w, ann), [(0, SCRIP, 10)]);
    assert_eq!(inv(&w, bo), [(0, SCRIP, MAX_STACK - 9)]);
    withdraw(&mut w, ann, 0, SCRIP, 1);
    let out = finish(&mut w, ann, bo);
    assert_eq!(closed(&out, ann), Some(true));
    assert_eq!(inv(&w, bo), [(0, SCRIP, MAX_STACK)]);
}

#[test]
fn what_cannot_be_offered() {
    let (mut w, ann, bo) = trading(&[(0, KEEPSAKE, 1), (1, SCRIP, 7), (2, SCRAP, 1)], &[]);
    let out = offer(&mut w, ann, 0, KEEPSAKE, 1);
    assert!(told(&out, ann).contains("can't be traded"));
    assert!(view(&out, bo).is_none());
    // The wrong item for the slot, an empty slot, a slot that does not exist, none of it.
    for (slot, item, amount) in [(1, SCRAP, 1), (9, SCRIP, 1), (200, SCRIP, 1), (1, SCRIP, 0)] {
        let out = offer(&mut w, ann, slot, item, amount);
        assert!(view(&out, bo).is_none(), "{slot} {item} {amount}");
    }
    // More than there is is all there is, and offering the same slot again adds nothing past it.
    let out = offer(&mut w, ann, 1, SCRIP, 5);
    assert_eq!(view(&out, bo).unwrap().theirs, [(1, SCRIP, 5)]);
    let out = offer(&mut w, ann, 1, SCRIP, 1000);
    assert_eq!(view(&out, bo).unwrap().theirs, [(1, SCRIP, 7)]);
    let out = offer(&mut w, ann, 1, SCRIP, 1);
    assert!(view(&out, bo).is_none(), "already all of it");
    offer(&mut w, ann, 2, SCRAP, 1);
    let out = offer(&mut w, ann, 2, SCRAP, ALL);
    assert!(view(&out, bo).is_none(), "one thing offered once");
    // Taking back more than is offered takes back what is.
    let out = withdraw(&mut w, ann, 1, SCRIP, 100);
    assert_eq!(view(&out, bo).unwrap().theirs, [(2, SCRAP, 1)]);
}

#[test]
fn an_offered_thing_that_is_dropped_eaten_or_worn_leaves_the_offer() {
    let cases: [(&str, u32, ClientMessage); 3] = [
        ("dropped", SCRAP, ClientMessage::DropItem { slot: 0 }),
        ("eaten", FISH, ClientMessage::Eat { slot: 0 }),
        ("worn", HAT, ClientMessage::Equip { slot: 0 }),
    ];
    for (what, item, msg) in cases {
        let (mut w, ann, bo) = trading(&[(0, item, 1)], &[]);
        offer(&mut w, ann, 0, item, 1);
        accept(&mut w, bo);
        // In one tick with the other's last word, which must then count for nothing.
        let revision = revision(&w);
        w.send(ann, msg);
        w.send(ann, ClientMessage::TradeAccept { revision });
        let out = w.step(1);
        let seen = view(&out, bo).expect("told");
        assert_eq!(seen.theirs, vec![], "{what}");
        assert_eq!(seen.marked, [0], "{what}");
        assert!(!seen.accepted && !seen.they_accepted, "{what}");
        assert_eq!(seen.stage, TradeStage::Offer, "{what}");
    }
}

#[test]
fn a_thing_moved_within_the_pack_stays_offered() {
    let (mut w, ann, bo) = trading(&[(0, SCRIP, 10), (1, SCRAP, 1)], &[]);
    offer(&mut w, ann, 0, SCRIP, 4);
    accept(&mut w, bo);
    let out = send(&mut w, ann, ClientMessage::MoveItem { from: 0, to: 1 });
    let seen = view(&out, bo).unwrap();
    assert_eq!(seen.theirs, [(1, SCRIP, 4)]);
    assert!(seen.accepted, "the same things are offered");
}

#[test]
fn trading_is_deterministic() {
    let run = || {
        let (mut w, ann, bo) = trading(&[(0, SCRIP, 10), (1, SCRAP, 1)], &[(0, HAT, 1)]);
        let mut digests = vec![w.digest()];
        offer(&mut w, ann, 0, SCRIP, 4);
        digests.push(w.digest());
        offer(&mut w, bo, 0, HAT, 1);
        accept(&mut w, ann);
        digests.push(w.digest());
        accept(&mut w, bo);
        both_accept(&mut w, ann, bo);
        assert!(w.world.trade_revision().is_none(), "swapped");
        digests.push(w.digest());
        digests
    };
    let first = run();
    assert_eq!(first, run());
    assert_ne!(first[0], first[1], "an offer is part of the state");
    assert_ne!(first[1], first[2], "and so is an acceptance");
}

/// Many random things two people might do, in any order. Nothing is ever made or lost.
#[test]
fn random_trading_conserves_every_item() {
    let start: [&[(u8, u32, u32)]; 2] = [
        &[
            (0, SCRIP, 50),
            (1, SCRAP, 1),
            (2, SCRAP, 1),
            (3, HAT, 1),
            (4, KEEPSAKE, 1),
        ],
        &[
            (0, SCRIP, MAX_STACK - 20),
            (1, SCRAP, 1),
            (5, HAT, 1),
            (7, FISH, 1),
        ],
    ];
    let wanted = totals(&[start[0].to_vec(), start[1].to_vec()]);
    let mut swaps = 0;
    for seed in 0..300 {
        let mut rng = Rng(seed);
        let (mut w, ann, bo) = trading(start[0], start[1]);
        let people = [ann, bo];
        for step in 0..150 {
            // One or two things a tick, by either of them.
            for _ in 0..rng.between(1, 2) {
                let who = people[rng.between(0, 1) as usize];
                let held = inv(&w, who);
                let pick = held
                    .get(rng.between(0, held.len().max(1) as u64 - 1) as usize)
                    .copied()
                    .unwrap_or((0, SCRAP, 1));
                let (slot, item) = (pick.0, pick.1);
                let amount = [1, 5, 30, ALL][rng.between(0, 3) as usize];
                let revision = w.world.trade_revision().unwrap_or(0);
                let msg = match rng.between(0, 13) {
                    0..=2 => ClientMessage::TradeOffer { slot, item, amount },
                    3 => ClientMessage::TradeWithdraw { slot, item, amount },
                    4..=8 => ClientMessage::TradeAccept { revision },
                    9 => ClientMessage::MoveItem {
                        from: slot,
                        to: rng.between(0, 27) as u8,
                    },
                    10 => ClientMessage::Equip { slot },
                    11 => ClientMessage::Unequip {
                        slot: gear_slot("head") as u8,
                    },
                    12 => {
                        let other = if who == ann { bo } else { ann };
                        ClientMessage::TradeRequest {
                            entity: pid(&w, other).0,
                        }
                    }
                    _ if rng.between(0, 9) == 0 => ClientMessage::TradeDecline,
                    _ => ClientMessage::TradeRequest {
                        entity: pid(&w, if who == ann { bo } else { ann }).0,
                    },
                };
                w.send(who, msg);
            }
            let out = w.step(1);
            swaps += u32::from(closed(&out, ann) == Some(true));
            let now = [inv(&w, ann), inv(&w, bo), worn(&w, ann), worn(&w, bo)];
            assert_eq!(totals(&now), wanted, "seed {seed}, step {step}");
        }
    }
    assert!(
        swaps > 100,
        "only {swaps} swaps: the test is not trying hard"
    );
}

fn worn(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    tuples(&w.world.equipment(pid(w, c)))
}

mod crash {
    use super::*;

    /// A database holding Ann and Bo as `trading` starts them, and the two saves their trade makes.
    async fn prepared(path: &std::path::Path) -> (Vec<SaveRequest>, BTreeMap<u32, u64>) {
        let (mut w, ann, bo) = trading(&[(0, SCRIP, 100)], &[(0, HAT, 1)]);
        let start = w.world.saves_for_all();
        offer(&mut w, ann, 0, SCRIP, 100);
        offer(&mut w, bo, 0, HAT, 1);
        finish(&mut w, ann, bo);
        let swapped = w.world.drain_saves();
        let (handle, persistence) = Persistence::start(SqliteStore::open(path).await.unwrap());
        for (name, save) in ["Ann", "Bo"].into_iter().zip(&start) {
            let loaded = handle
                .load(name.into(), save.snapshot().clone())
                .await
                .unwrap();
            assert_eq!(loaded.id, save.character_id);
        }
        persistence.shutdown().await;
        let had = start
            .iter()
            .map(|s| tuples(&s.snapshot().inventory))
            .collect::<Vec<_>>();
        (swapped, totals(&had))
    }

    async fn reload(path: &std::path::Path) -> Vec<Vec<(u8, u32, u32)>> {
        let store = SqliteStore::open(path).await.unwrap();
        let (handle, persistence) = Persistence::start(store);
        let mut packs = Vec::new();
        for name in ["Ann", "Bo"] {
            let loaded = handle.load(name.into(), blank()).await.unwrap();
            assert!(!loaded.is_new);
            packs.push(tuples(&loaded.snapshot.inventory));
        }
        persistence.shutdown().await;
        packs
    }

    fn blank() -> CharacterSnapshot {
        let (w, _, _) = trading(&[], &[]);
        w.world.saves_for_all().remove(0).snapshot.unwrap()
    }

    async fn sql(path: &std::path::Path, text: &'static str) {
        let store = SqliteStore::open(path).await.unwrap();
        sqlx::query(text).execute(store.pool()).await.unwrap();
        store.pool().close().await;
    }

    /// The database fails at each point of the joint write in turn, and the server dies there.
    #[tokio::test]
    async fn a_crash_around_the_two_saves_keeps_both_or_neither() {
        let failures: [(&str, &str); 3] = [
            (
                "at the first character",
                "CREATE TRIGGER boom BEFORE UPDATE ON characters WHEN NEW.id = 1 BEGIN SELECT RAISE(ABORT, 'x'); END",
            ),
            (
                "between the two",
                "CREATE TRIGGER boom BEFORE UPDATE ON characters WHEN NEW.id = 2 BEGIN SELECT RAISE(ABORT, 'x'); END",
            ),
            (
                "after both, before the commit",
                "CREATE TRIGGER boom BEFORE INSERT ON item_audit WHEN NEW.character_id = 2 BEGIN SELECT RAISE(ABORT, 'x'); END",
            ),
        ];
        for (what, trigger) in failures {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("game.db");
            let (saves, wanted) = prepared(&path).await;
            sql(&path, trigger).await;
            let store = SqliteStore::open(&path).await.unwrap();
            let line = store.pool().clone();
            let (handle, persistence) = Persistence::start(store);
            handle.try_save_all(saves.clone());
            assert!(handle.flush().await.is_err(), "{what}");
            // Later, one of them is saved again by themself: the pair still goes together or not at all.
            let mut later = saves[0].clone();
            later.with = None;
            later.audit = Vec::new();
            handle.try_save(later);
            assert!(handle.flush().await.is_err(), "{what}");
            // The server dies with the write outstanding.
            persistence.kill().await;
            // As the system would: a connection still closing keeps the file to itself for a moment.
            line.close().await;
            let packs = reload(&path).await;
            assert_eq!(packs, [vec![(0, SCRIP, 100)], vec![(0, HAT, 1)]], "{what}");
            assert_eq!(totals(&packs), wanted, "{what}");

            // Without the fault both land, in one write.
            sql(&path, "DROP TRIGGER boom").await;
            let (handle, persistence) = Persistence::start(SqliteStore::open(&path).await.unwrap());
            handle.try_save_all(saves);
            persistence.shutdown().await;
            let packs = reload(&path).await;
            assert_eq!(packs, [vec![(0, HAT, 1)], vec![(0, SCRIP, 100)]], "{what}");
            assert_eq!(totals(&packs), wanted, "{what}");
        }
    }

    #[tokio::test]
    async fn the_audit_lines_of_both_sides_are_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.db");
        let (saves, _) = prepared(&path).await;
        let (handle, persistence) = Persistence::start(SqliteStore::open(&path).await.unwrap());
        handle.try_save_all(saves);
        persistence.shutdown().await;
        let store = SqliteStore::open(&path).await.unwrap();
        let rows: Vec<(i64, i64, i64, String)> =
            sqlx::query_as("SELECT character_id, item, count, reason FROM item_audit ORDER BY id")
                .fetch_all(store.pool())
                .await
                .unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows.iter().map(|r| r.2).sum::<i64>(), 0);
    }
}
