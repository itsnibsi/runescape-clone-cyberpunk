use super::aggression_tests::one;
use super::combat_tests::{DOG, dog};
use super::player::{ConnId, PlayerId};
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use crate::script::read_sources;
use shared::protocol::HitKind;

fn say(w: &mut TestWorld, who: ConnId, text: &str) {
    w.step(3);
    w.send(who, ClientMessage::Say { text: text.into() });
    w.step(1);
}

/// People beside something with 100 hit points that does not come back for a while.
fn hunters(names: &[&str], each: bool) -> (TestWorld, Vec<(ConnId, PlayerId)>) {
    let mut w = one(Fight {
        health: 100,
        respawn: 1000,
        each,
        ..dog()
    });
    let who = names
        .iter()
        .map(|name| {
            let c = w.join_as(name, TileCoord::new(30, 32, 0));
            w.step(1);
            (c, w.world.player_for(c).unwrap())
        })
        .collect();
    (w, who)
}

fn party(w: &mut TestWorld, who: &[(ConnId, PlayerId)], names: &[&str]) {
    for (i, name) in names.iter().enumerate().skip(1) {
        say(w, who[0].0, &format!("/invite {name}"));
        say(w, who[i].0, "/accept");
    }
    assert_eq!(w.world.party_with(who[0].1).len(), names.len());
}

/// Whose drops lie there, by place in `who`, in order.
fn owners(w: &TestWorld, who: &[(ConnId, PlayerId)]) -> Vec<usize> {
    let mut found: Vec<usize> = w
        .world
        .ground
        .values()
        .filter_map(|g| g.owner)
        .filter_map(|o| {
            who.iter()
                .position(|(_, id)| w.world.players[id].character_id == o)
        })
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn who_did_the_most_has_it_not_who_struck_last() {
    let (mut w, who) = hunters(&["Ann", "Bob"], false);
    w.world.hurt(who[0].1.0, DOG, 90, HitKind::Hit);
    w.world.hurt(who[1].1.0, DOG, 10, HitKind::Hit);
    assert!(!w.world.npcs.contains_key(&DOG));
    assert_eq!(owners(&w, &who), [0]);
}

#[test]
fn a_party_counts_as_one_and_takes_turns() {
    let names = ["Ann", "Bob", "Cyd"];
    let (mut w, who) = hunters(&names, false);
    party(&mut w, &who[1..], &names[1..]);
    let mut had = Vec::new();
    for _ in 0..2 {
        w.world.hurt(who[0].1.0, DOG, 40, HitKind::Hit);
        w.world.hurt(who[1].1.0, DOG, 30, HitKind::Hit);
        w.world.hurt(who[2].1.0, DOG, 30, HitKind::Hit);
        had.extend(owners(&w, &who));
        w.world.ground.clear();
        for r in &mut w.world.respawning {
            r.at = 0;
        }
        w.step(1);
    }
    assert_eq!(had, [1, 2], "60 between them beats 40 alone");
}

#[test]
fn what_is_for_each_is_rolled_for_everyone_who_helped() {
    let names = ["Ann", "Bob", "Cyd"];
    let (mut w, who) = hunters(&names, true);
    party(&mut w, &who, &names);
    w.world.hurt(who[0].1.0, DOG, 50, HitKind::Hit);
    w.world.hurt(who[1].1.0, DOG, 50, HitKind::Hit);
    assert_eq!(owners(&w, &who), [0, 1], "Cyd only watched");
}

#[test]
fn a_stranger_gets_nothing_of_what_is_for_each() {
    let (mut w, who) = hunters(&["Ann", "Bob"], true);
    w.world.hurt(who[0].1.0, DOG, 60, HitKind::Hit);
    w.world.hurt(who[1].1.0, DOG, 40, HitKind::Hit);
    assert_eq!(owners(&w, &who), [0]);
}

#[test]
fn whoever_left_the_world_is_not_waited_for() {
    let (mut w, who) = hunters(&["Ann", "Bob"], false);
    w.world.hurt(who[0].1.0, DOG, 90, HitKind::Hit);
    w.leave(who[0].0);
    w.step(1);
    w.world.hurt(who[1].1.0, DOG, 10, HitKind::Hit);
    assert_eq!(owners(&w, &who[1..]), [0]);
}

#[test]
fn the_shipped_rule_asks_for_a_share_of_the_work_and_being_near() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = shared::content::Content::load(&root).unwrap();
    let sources = read_sources(&root).unwrap();
    let host = ScriptHost::load(&sources, &content).unwrap();
    let counts = |dealt, tiles| host.formula("kill_credit", &[dealt, 1000, tiles]).unwrap();
    assert_eq!([counts(20, 5), counts(19, 5), counts(20, 33)], [1, 0, 0]);
}
