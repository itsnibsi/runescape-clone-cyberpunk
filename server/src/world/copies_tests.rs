use super::aggression_tests::one;
use super::combat_tests::{BONE, dog};
use super::player::{ConnId, PlayerId};
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use crate::persist::snapshot::CharacterSnapshot;
use shared::instances::Instance;
use shared::inventory::ItemStack;
use shared::protocol::HitKind;

const DEN: &str = "instance.den";
const DOOR: TileCoord = TileCoord::new(10, 10, 0);

/// The den is where `one`'s creature stands; its door is far off.
fn den(w: &mut TestWorld) {
    let mut npcs: Vec<SceneNpc> = w.world.npcs.values().map(|n| n.scene.clone()).collect();
    w.world.cfg.instances = vec![Instance {
        key: DEN.into(),
        min: [25, 25],
        max: [45, 45],
        level: 0,
        entry: [30, 32],
        door: (DOOR.x, DOOR.y, DOOR.plane),
        most: 2,
    }];
    let instances = w.world.cfg.instances.clone();
    w.world.copies.keep(&mut npcs, &instances);
    w.world.npcs.clear();
}

fn people(names: &[&str]) -> (TestWorld, Vec<(ConnId, PlayerId)>) {
    let mut w = one(Fight {
        health: 1000,
        ..dog()
    });
    den(&mut w);
    let who = names.iter().map(|n| arrive(&mut w, n)).collect();
    (w, who)
}

fn arrive(w: &mut TestWorld, name: &str) -> (ConnId, PlayerId) {
    let c = w.join_as(name, DOOR);
    w.step(1);
    (c, w.world.player_for(c).unwrap())
}

fn say(w: &mut TestWorld, who: ConnId, text: &str) {
    w.step(3);
    w.send(who, ClientMessage::Say { text: text.into() });
    w.step(1);
}

fn enter(w: &mut TestWorld, who: PlayerId) -> &'static str {
    let answer = w.world.enter_instance(who, DEN, &mut Vec::new());
    w.step(2);
    answer
}

fn pos(w: &TestWorld, who: PlayerId) -> TileCoord {
    w.world.players[&who].pos
}

fn creature_by(w: &TestWorld, who: PlayerId) -> u32 {
    let plane = pos(w, who).plane;
    let mut all = w.world.npcs.iter().filter(|(_, n)| n.pos.plane == plane);
    let found = *all.next().unwrap().0;
    assert!(all.next().is_none(), "one each");
    found
}

#[test]
fn nothing_is_there_until_somebody_goes_in_and_nothing_after_they_left() {
    let (mut w, who) = people(&["Ann"]);
    assert!(w.world.npcs.is_empty());
    assert_eq!(enter(&mut w, who[0].1), "ok");
    assert_eq!(pos(&w, who[0].1).copy(), 1);
    assert_eq!(w.world.npcs.len(), 1);
    assert!(w.world.leave_instance(who[0].1, &mut Vec::new()));
    w.step(1);
    assert_eq!(pos(&w, who[0].1), DOOR);
    assert!(w.world.npcs.is_empty());
    assert!(!w.world.leave_instance(who[0].1, &mut Vec::new()));
}

#[test]
fn strangers_get_one_each_and_never_meet() {
    let (mut w, who) = people(&["Ann", "Bob"]);
    let (ann, bob) = (who[0].1, who[1].1);
    enter(&mut w, ann);
    enter(&mut w, bob);
    assert_ne!(pos(&w, ann).plane, pos(&w, bob).plane);
    assert_eq!(pos(&w, ann).real(), pos(&w, bob).real());
    let (hers, his) = (creature_by(&w, ann), creature_by(&w, bob));
    let seen = |id: PlayerId| w.world.players[&id].known.clone();
    assert!(seen(ann).contains(&hers) && !seen(ann).contains(&his));
    assert!(!seen(ann).contains(&bob.0) && !seen(bob).contains(&ann.0));
    // Nor is what one leaves behind there for the other, however long it lies.
    let at = pos(&w, ann);
    let bone = ItemStack {
        item: BONE,
        count: 1,
    };
    w.world.lay_drop(at, bone, None);
    w.step(3);
    assert_eq!(w.world.players[&ann].ground_known.len(), 1);
    assert!(w.world.players[&bob].ground_known.is_empty());
    w.world.hurt(ann.0, hers, 10, HitKind::Hit);
    assert_eq!(w.world.npcs[&his].creature.health, 1000);
}

#[test]
fn a_party_shares_one_until_it_is_full() {
    let (mut w, who) = people(&["Ann", "Bob", "Cyd"]);
    for (name, (conn, _)) in ["Bob", "Cyd"].iter().zip(&who[1..]) {
        say(&mut w, who[0].0, &format!("/invite {name}"));
        say(&mut w, *conn, "/accept");
    }
    assert_eq!(enter(&mut w, who[0].1), "ok");
    assert_eq!(enter(&mut w, who[1].1), "ok");
    assert_eq!(enter(&mut w, who[2].1), "full");
    assert_eq!(pos(&w, who[0].1).plane, pos(&w, who[1].1).plane);
    assert!(w.world.players[&who[0].1].known.contains(&who[1].1.0));
    // Leaving the party does not put you out of the place.
    say(&mut w, who[1].0, "/leave");
    assert_eq!(pos(&w, who[1].1).copy(), 1);
}

#[test]
fn what_lies_there_keeps_it_open_for_who_was_in_it() {
    let (mut w, who) = people(&["Ann", "Bob"]);
    let ann = who[0].1;
    enter(&mut w, ann);
    let (at, theirs) = (pos(&w, ann), creature_by(&w, ann));
    let bone = ItemStack {
        item: BONE,
        count: 1,
    };
    w.world.lay_drop(at, bone, None);
    w.world.leave_instance(ann, &mut Vec::new());
    w.step(5);
    enter(&mut w, who[1].1);
    assert_eq!(pos(&w, who[1].1).copy(), 2, "somebody else's is not theirs");
    enter(&mut w, ann);
    assert_eq!(creature_by(&w, ann), theirs, "the same one");
}

#[test]
fn what_falls_there_does_not_come_back() {
    let (mut w, who) = people(&["Ann"]);
    enter(&mut w, who[0].1);
    let there = creature_by(&w, who[0].1);
    w.world.hurt(who[0].1.0, there, 1000, HitKind::Hit);
    w.beats(30);
    assert!(w.world.npcs.is_empty());
}

#[test]
fn a_save_from_inside_begins_at_the_door() {
    let (mut w, who) = people(&["Ann"]);
    enter(&mut w, who[0].1);
    let saved = save_of(&w.world.players[&who[0].1]).snapshot.unwrap();
    let text = serde_json::to_string(&saved).unwrap();
    let read: CharacterSnapshot = serde_json::from_str(&text).unwrap();
    let at = read.position;
    assert_eq!(at.copy(), 0, "a copy is never written down");
    let c = w.join_as("Bob", at);
    w.step(1);
    let bob = w.world.player_for(c).unwrap();
    assert_eq!(pos(&w, bob), DOOR);
}

#[test]
fn a_dropped_line_keeps_the_place() {
    let (mut w, who) = people(&["Ann"]);
    w.world.cfg.linger = true;
    let ann = who[0].1;
    enter(&mut w, ann);
    let (at, there) = (pos(&w, ann), creature_by(&w, ann));
    w.lose(who[0].0);
    w.step(20);
    let c = w.take_over("Ann");
    let out = w.step(1);
    assert_eq!(pos(&w, ann), at);
    assert_eq!(w.world.player_for(c), Some(ann));
    assert!(w.world.players[&ann].known.contains(&there), "{out:?}");
}

#[test]
fn new_maps_put_everybody_and_their_things_outside() {
    let (mut w, who) = people(&["Ann"]);
    let ann = who[0].1;
    enter(&mut w, ann);
    let bone = ItemStack {
        item: BONE,
        count: 1,
    };
    let at = pos(&w, ann);
    w.world.lay_drop(at, bone, None);
    w.world.end_copies();
    assert_eq!(pos(&w, ann), DOOR);
    assert!(w.world.ground.values().all(|l| l.position == DOOR));
    assert!(w.world.npcs.is_empty());
}
