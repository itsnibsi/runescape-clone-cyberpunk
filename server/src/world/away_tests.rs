use super::aggression_tests::{hunter, one, target_of};
use super::away::{LINGER_MOST_TICKS, LINGER_TICKS};
use super::combat_tests::{DOG, health};
use super::player::{ConnId, PlayerId};
use super::trade_tests::{SCRAP, SCRIP, ask, person, send, world};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};
use std::collections::BTreeSet;

fn online(mut w: TestWorld) -> TestWorld {
    w.world.cfg.linger = true;
    w
}

fn pid(w: &TestWorld, c: ConnId) -> PlayerId {
    w.world.player_for(c).expect("has a player")
}

fn to(out: &[Outbound], c: ConnId) -> Vec<&ServerMessage> {
    out.iter().filter(|o| o.conn == c).map(|o| &o.msg).collect()
}

/// The sorts of message, by the name of each.
fn sorts(out: &[Outbound], c: ConnId) -> BTreeSet<String> {
    let word = |m: &&ServerMessage| {
        let text = format!("{m:?}");
        let end = text.find([' ', '(', '{']).unwrap_or(text.len());
        text[..end].to_string()
    };
    to(out, c).iter().map(word).collect()
}

#[test]
fn alone_a_lost_line_is_a_leave() {
    let mut w = world();
    let c = person(&mut w, "Ann", 30, &[(0, SCRAP, 1)]);
    w.world.drain_saves();
    w.lose(c);
    w.step(1);
    assert_eq!(w.world.player_count(), 0);
    assert_eq!(w.world.drain_saves().len(), 1);
}

#[test]
fn a_character_waits_for_its_player_and_then_goes_with_a_save() {
    let mut w = online(world());
    let c = person(&mut w, "Ann", 30, &[(0, SCRAP, 1)]);
    w.walk(c, 60, 32, false);
    w.beats(2);
    w.lose(c);
    w.step(1);
    let stopped = w.pos(c);
    w.world.drain_saves();
    w.step(u32::try_from(LINGER_TICKS).unwrap() - 1);
    assert_eq!(w.world.player_count(), 1);
    assert_eq!(w.pos(c), stopped, "nobody walks on by themself");
    w.step(1);
    assert_eq!(w.world.player_count(), 0);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].snapshot().position, stopped);
    assert_eq!(saves[0].snapshot().inventory.len(), 1);
}

#[test]
fn leaving_on_purpose_and_at_peace_is_at_once() {
    let mut w = online(world());
    let c = person(&mut w, "Ann", 30, &[]);
    w.leave(c);
    w.step(1);
    assert_eq!(w.world.player_count(), 0);
}

#[test]
fn no_way_of_leaving_ends_a_fight() {
    for on_purpose in [true, false] {
        let mut w = online(one(hunter()));
        let c = w.join_as("Ann", TileCoord::new(32, 32, 0));
        w.step(1);
        let id = pid(&w, c);
        w.beats(10);
        assert_eq!(target_of(&w, DOG), Some(id.0));
        let before = health(&w, id);
        if on_purpose {
            w.leave(c);
        } else {
            w.lose(c);
        }
        // Long past the time a peaceful character waits, if it lives that long.
        let mut hurt = false;
        for _ in 0..LINGER_TICKS + 50 {
            w.step(1);
            if target_of(&w, DOG) == Some(id.0) {
                assert_eq!(w.world.player_count(), 1, "gone from under the dog's nose");
            }
            hurt |= w.world.player_count() == 1 && health(&w, id) < before;
        }
        assert!(hurt, "it can still be hit");
    }
}

#[test]
fn a_fight_that_never_ends_does_not_keep_anyone_for_ever() {
    let mut w = online(one(hunter()));
    let c = w.join_as("Ann", TileCoord::new(32, 32, 0));
    w.step(1);
    let id = pid(&w, c);
    w.beats(10);
    w.world.players.get_mut(&id).unwrap().god = true;
    w.leave(c);
    w.step(u32::try_from(LINGER_MOST_TICKS).unwrap() - 1);
    assert_eq!(w.world.player_count(), 1);
    w.step(3);
    assert_eq!(w.world.player_count(), 0);
}

#[test]
fn leaving_in_a_fight_is_done_when_the_fight_is() {
    let mut w = online(one(hunter()));
    let c = w.join_as("Ann", TileCoord::new(32, 32, 0));
    w.step(1);
    w.beats(10);
    let id = pid(&w, c);
    w.leave(c);
    w.step(1);
    assert_eq!(w.world.player_count(), 1);
    // The dog is gone: six beats after the last blow so are they.
    w.world.npcs.clear();
    let last = w.world.players[&id].creature.last_fight;
    while w.world.player_count() == 1 {
        w.step(1);
        assert!(w.world.tick_count() <= last + 36);
    }
    assert_eq!(w.world.tick_count(), last + 36);
}

#[test]
fn signing_in_again_goes_on_with_the_same_character_in_the_same_fight() {
    for dropped in [true, false] {
        let mut w = online(one(hunter()));
        let old = w.join_as("Ann", TileCoord::new(32, 32, 0));
        w.step(1);
        let id = pid(&w, old);
        w.beats(10);
        if dropped {
            w.lose(old);
            w.step(5);
        }
        let (pos, hp) = (w.pos(old), health(&w, id));
        assert!(hp < 100, "the dog has bitten");
        w.world.drain_taken_over();
        let new = w.take_over("ann");
        // What the old connection still had under way counts for nothing.
        w.send(
            old,
            ClientMessage::WalkTo {
                x: 1,
                y: 1,
                run: true,
            },
        );
        let out = w.step(1);
        assert_eq!(w.world.player_count(), 1);
        assert_eq!(w.world.drain_taken_over(), [(old, new)]);
        assert_eq!(w.world.player_for(old), None);
        assert_eq!(pid(&w, new), id);
        assert_eq!(w.pos(new), pos);
        assert_eq!(target_of(&w, DOG), Some(id.0), "the dog has not let go");
        assert!(health(&w, id) <= hp, "no healing by it");
        assert!(matches!(
            to(&out, new)[0],
            ServerMessage::Welcome { player_id, position, .. }
                if *player_id == id.0 && *position == pos
        ));
        // And they stay: nobody is away any more.
        w.world.npcs.clear();
        w.step(u32::try_from(LINGER_TICKS).unwrap() + 100);
        assert_eq!(w.world.player_count(), 1);
    }
}

#[test]
fn taking_over_tells_a_client_all_that_signing_in_does() {
    let mut w = online(world());
    person(&mut w, "Bo", 31, &[]);
    let change = |p: &mut PlayerProfile| {
        p.layout = "{}".into();
        p.inventory = vec![SlotItem {
            slot: 3,
            item: SCRIP,
            count: 7,
        }];
        p.bank = p.inventory.clone();
        p.worn = vec![SlotItem {
            slot: 0,
            item: SCRAP,
            count: 1,
        }];
        p.skills = vec![(0, 5000)];
        p.cache = Some(shared::protocol::RecoveryCache {
            position: TileCoord::new(33, 33, 0),
            items: Vec::new(),
            ticks_left: 500,
        });
    };
    let first = w.join_with("Ann", TileCoord::new(30, 32, 0), change);
    let joined = w.step(3);
    let second = w.take_over("Ann");
    let resumed = w.step(3);
    let missing: Vec<_> = sorts(&joined, first)
        .difference(&sorts(&resumed, second))
        .cloned()
        .collect();
    assert!(missing.is_empty(), "never told again: {missing:?}");
    let carried = |out: &[Outbound], c| {
        to(out, c).into_iter().find_map(|m| match m {
            ServerMessage::Inventory { items } => Some(items.clone()),
            _ => None,
        })
    };
    assert_eq!(carried(&joined, first), carried(&resumed, second));
}

#[test]
fn a_new_client_can_steer_at_once() {
    let mut w = online(world());
    let old = person(&mut w, "Ann", 30, &[]);
    let id = pid(&w, old);
    // The old client had been put somewhere: it counted one more than a new one does.
    w.tele(old, 40, 32);
    w.step(1);
    let new = w.take_over("Ann");
    w.step(1);
    let (from, turn) = w.world.steers_from(id).unwrap();
    assert_eq!(turn, 0);
    let mut spot = from;
    spot.x += 20;
    let steer = ClientMessage::Steer {
        seq: 1,
        turn: 0,
        to: spot,
        facing: 0,
    };
    let out = send(&mut w, new, steer);
    assert!(
        to(&out, new)
            .iter()
            .any(|m| matches!(m, ServerMessage::Steered { seq: 1 }))
    );
    assert!(
        !to(&out, new)
            .iter()
            .any(|m| matches!(m, ServerMessage::PutBack { .. }))
    );
}

#[test]
fn a_trade_ends_with_everything_where_it_was() {
    for again in [true, false] {
        let mut w = online(world());
        let ann = person(&mut w, "Ann", 30, &[(0, SCRAP, 1), (1, SCRIP, 50)]);
        let bo = person(&mut w, "Bo", 31, &[(0, SCRIP, 9)]);
        ask(&mut w, ann, bo);
        ask(&mut w, bo, ann);
        let offer = ClientMessage::TradeOffer {
            slot: 1,
            item: SCRIP,
            amount: 50,
        };
        send(&mut w, ann, offer);
        let (a, b) = (pid(&w, ann), pid(&w, bo));
        let before = (w.world.inventory(a), w.world.inventory(b));
        if again {
            w.take_over("Ann");
        } else {
            w.lose(ann);
        }
        let out = w.step(1);
        assert!(to(&out, bo).contains(&&ServerMessage::TradeClosed { done: false }));
        assert_eq!((w.world.inventory(a), w.world.inventory(b)), before);
    }
}

#[test]
fn nobody_is_taken_over_who_is_not_there_and_nobody_is_in_twice() {
    let mut w = online(world());
    let ann = person(&mut w, "Ann", 30, &[]);
    let nobody = w.take_over("Cy");
    // Gone in the same tick, before the other is heard.
    w.leave(ann);
    let late = w.take_over("Ann");
    let out = w.step(1);
    assert_eq!(w.world.player_count(), 0);
    assert!(w.world.player_for(nobody).is_none() && w.world.player_for(late).is_none());
    assert!(to(&out, late).is_empty());
    // Whatever goes wrong outside, one character is in the world once.
    let first = w.join_with("Dee", TileCoord::new(30, 32, 0), |p| p.character_id = 77);
    let second = w.join_with("Dee", TileCoord::new(30, 32, 0), |p| p.character_id = 77);
    w.step(1);
    assert!(w.world.player_for(first).is_some() && w.world.player_for(second).is_none());
}
