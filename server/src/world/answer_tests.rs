//! The answers to a blow that is shown first: a parry, a late dodge, a stun; and the opening each wins.

use super::combat_tests::{DOG, HOME, attack, dog, kinds, scene, t};
use super::demo::open_map;
use super::player::ConnId;
use super::scene::Fight;
use super::work_fixture::{content, id_of, shipped_and};
use super::*;
use crate::harness::TestWorld;
use shared::combat::{
    ADRENALINE_ANSWER, LATE_DODGE_TICKS, OPEN_BEATS, PARRY_TICKS, PARRY_WAIT_TICKS,
};
use shared::constants::TICKS_PER_BEAT_U32;
use shared::protocol::{ClientMessage, Effect, HitKind, ServerMessage};

/// How long the test creature's tell is, in ticks.
const TELL: u64 = 12;

/// A creature whose every attack is a tell `reach` tiles each way, against someone who will not fall.
fn arena(seed: u64, reach: u32) -> (TestWorld, ConnId, PlayerId) {
    let fight = Fight {
        health: 100_000,
        attack: 99,
        strength: 20,
        speed: 8,
        leash: 8,
        ..dog()
    };
    let mut scene = scene(fight);
    scene.npcs[0].npc = id_of("npc.acres_cat");
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let script = format!(
        r#"--!strict
local Combat = require("./shared/combat")
on_event("attack:npc.acres_cat", function(e: AttackEvent)
    mark(e.target, 2, {reach})
    wait_ticks({TELL})
    if on_mark(e.target) then
        Combat.heavy(e.actor, e.target, 200)
    else
        hp.strike(e.target, 0, "miss")
    end
end)
"#
    );
    w.world.set_scripts_quietly(shipped_and(&[], &script), None);
    let c = w.join_as("Me", t(HOME.0 - 1, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    attack(&mut w, c);
    (w, c, id)
}

/// On to the tick a tell is shown.
fn until_told(w: &mut TestWorld) {
    for _ in 0..400 {
        w.step(1);
        if w.world.npcs[&DOG].creature.mark.is_some() {
            return;
        }
    }
    panic!("no tell in 400 ticks");
}

/// A click out of a wide mark is a step out of the way: once the blow has landed they go back in and strike, unasked.
#[test]
fn whoever_steps_out_of_a_blow_goes_back_in() {
    let (mut w, c, id) = arena(3, 1);
    until_told(&mut w);
    w.world.npcs.get_mut(&DOG).unwrap().busy = 1_000_000; // it does not come after them
    w.walk(c, HOME.0 - 4, HOME.1, true);
    let out = w.step(u32::try_from(TELL).unwrap());
    assert_eq!(w.pos(c), t(HOME.0 - 4, HOME.1), "back too soon");
    assert!(blows(&out, c).iter().all(|b| b.0 == 0), "it struck them");
    let out = w.step(40);
    assert_eq!(w.pos(c), t(HOME.0 - 1, HOME.1));
    assert!(kinds(&out, c).iter().any(|k| k.0 == id.0), "never struck");
}

/// The same with the way out clicked in two goes.
#[test]
fn two_clicks_out_of_a_blow_are_one_step_away() {
    let (mut w, c, id) = arena(3, 1);
    until_told(&mut w);
    w.world.npcs.get_mut(&DOG).unwrap().busy = 1_000_000;
    w.walk(c, HOME.0 - 3, HOME.1, true);
    w.step(3);
    w.walk(c, HOME.0 - 5, HOME.1, true);
    w.step(1);
    let until = w.world.players[&id].steering.holds_until;
    assert!(until < u64::MAX && until > w.world.tick);
}

fn parry(w: &mut TestWorld, c: ConnId) {
    w.send(c, ClientMessage::Parry);
}

/// What the creature's blows came to.
fn blows(out: &[Outbound], c: ConnId) -> Vec<(u32, HitKind)> {
    let all = kinds(out, c).into_iter();
    all.filter(|k| k.0 == DOG).map(|k| (k.2, k.3)).collect()
}

fn opened(out: &[Outbound]) -> bool {
    out.iter().any(|o| {
        matches!(
            o.msg,
            ServerMessage::Effect {
                entity: DOG,
                effect: Effect::Open,
                ticks,
            } if ticks == OPEN_BEATS * TICKS_PER_BEAT_U32
        )
    })
}

fn waits(out: &[Outbound]) -> Vec<u32> {
    out.iter()
        .filter_map(|o| match o.msg {
            ServerMessage::ParryWait { ticks } => Some(ticks),
            _ => None,
        })
        .collect()
}

/// Parry so that the blow lands `after` ticks into it, and what came of it.
fn parry_early_by(reach: u32, after: u64) -> (Vec<(u32, HitKind)>, bool, TestWorld, PlayerId) {
    let (mut w, c, id) = arena(3, reach);
    until_told(&mut w);
    // The tick that hears the parry is its first.
    w.step(u32::try_from(TELL - after - 1).unwrap());
    w.world.players.get_mut(&id).unwrap().adrenaline = 0;
    parry(&mut w, c);
    let out = w.step(u32::try_from(after + 1).unwrap());
    (blows(&out, c), opened(&out), w, id)
}

#[test]
fn a_parry_in_time_turns_an_aimed_blow_and_opens_the_creature() {
    for after in [0, PARRY_TICKS - 1] {
        let (blows, open, w, id) = parry_early_by(0, after);
        assert_eq!(blows, [(0, HitKind::Parried)], "{after} ticks in");
        assert!(open, "{after} ticks in");
        let player = &w.world.players[&id];
        assert!(player.adrenaline >= ADRENALINE_ANSWER);
        assert!(player.creature.parry_ready <= w.world.tick, "given back");
    }
}

#[test]
fn a_parry_too_early_or_too_late_does_nothing() {
    let (landed, open, w, id) = parry_early_by(0, PARRY_TICKS);
    assert!(
        matches!(landed[..], [(1.., HitKind::Hit)]) && !open,
        "{landed:?}"
    );
    assert!(w.world.players[&id].creature.parry_ready > w.world.tick);

    let (mut w, c, _) = arena(3, 0);
    until_told(&mut w);
    let out = w.step(u32::try_from(TELL).unwrap());
    assert!(matches!(blows(&out, c)[..], [(1.., HitKind::Hit)]));
    parry(&mut w, c);
    assert!(!opened(&w.step(1)));
}

#[test]
fn a_wide_blow_cannot_be_parried() {
    let (blows, open, _, _) = parry_early_by(1, 1);
    assert!(matches!(blows[..], [(1.., HitKind::Hit)]), "{blows:?}");
    assert!(!open);
}

#[test]
fn a_parry_waits_before_the_next_and_says_how_long() {
    let (mut w, c, id) = arena(3, 0);
    w.world.npcs.get_mut(&DOG).unwrap().creature.stunned_until = u64::MAX;
    parry(&mut w, c);
    let wait = u32::try_from(PARRY_WAIT_TICKS).unwrap();
    assert_eq!(waits(&w.step(1)), [wait]);
    let until = w.world.players[&id].creature.parry_until;
    w.step(9);
    parry(&mut w, c);
    assert_eq!(waits(&w.step(1)), [wait - 10], "told again, not renewed");
    assert_eq!(w.world.players[&id].creature.parry_until, until);
    w.step(wait - 11);
    parry(&mut w, c);
    assert_eq!(waits(&w.step(1)), [wait]);
}

#[test]
fn a_plain_swing_is_turned_without_an_opening() {
    let fight = Fight {
        health: 100_000,
        attack: 99,
        strength: 20,
        ..dog()
    };
    let mut w = combat_tests::world_with(fight, 5);
    let (c, id) = combat_tests::joined(&mut w);
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    let mut turned = 0;
    for _ in 0..600 {
        let creature = &mut w.world.players.get_mut(&id).unwrap().creature;
        creature.health = 100;
        creature.parry_ready = 0;
        parry(&mut w, c);
        let out = w.step(1);
        assert!(!opened(&out));
        for (damage, kind) in blows(&out, c) {
            assert!(damage == 0 && matches!(kind, HitKind::Parried | HitKind::Miss));
            turned += u32::from(kind == HitKind::Parried);
        }
    }
    assert!(turned > 5, "{turned}");
}

/// They have steered to a tile west of the creature; one who steers is not walked back to their target.
fn moved_to(w: &mut TestWorld, id: PlayerId, x: i32) {
    let player = w.world.players.get_mut(&id).unwrap();
    player.pos = t(x, HOME.1);
    player.steering.free = true;
}

/// Spend a dodge `before` ticks ahead of the blow and get off the mark; whether it opened the creature.
fn dodge_ahead(before: u64, reach: u32, away: i32) -> (Vec<(u32, HitKind)>, bool) {
    let (mut w, c, id) = arena(3, reach);
    until_told(&mut w);
    w.step(u32::try_from(TELL - before - 1).unwrap());
    w.send(c, ClientMessage::Dodge);
    let mut out = w.step(1);
    // Where the dodge took them; the way there is steering's own tests' business.
    moved_to(&mut w, id, HOME.0 - 1 - away);
    out.extend(w.step(u32::try_from(before).unwrap()));
    (blows(&out, c), opened(&out))
}

#[test]
fn only_a_late_dodge_off_the_mark_opens_it() {
    for reach in [0, 1] {
        let off = 1 + i32::try_from(reach).unwrap();
        let (blows, open) = dodge_ahead(LATE_DODGE_TICKS, reach, off);
        assert_eq!((&blows[..], open), (&[(0, HitKind::Miss)][..], true));
        let (blows, open) = dodge_ahead(LATE_DODGE_TICKS + 1, reach, off);
        assert_eq!((&blows[..], open), (&[(0, HitKind::Miss)][..], false));
        let (blows, open) = dodge_ahead(3, reach, off - 1);
        assert!(matches!(blows[..], [(1.., HitKind::Hit)]), "still on it");
        assert!(!open);
    }
}

#[test]
fn stepping_off_without_a_dodge_opens_nothing() {
    let (mut w, c, id) = arena(3, 0);
    until_told(&mut w);
    moved_to(&mut w, id, HOME.0 - 2);
    let out = w.step(u32::try_from(TELL).unwrap());
    assert_eq!(blows(&out, c), [(0, HitKind::Miss)]);
    assert!(!opened(&out));
}

#[test]
fn a_stun_during_a_tell_calls_it_off_and_opens_it() {
    let (mut w, c, id) = arena(3, 1);
    until_told(&mut w);
    w.step(2);
    let stun = crate::script::Affliction::Stun { beats: 1 };
    w.world.afflict(id.0, DOG, stun);
    let out = w.step(u32::try_from(TELL).unwrap());
    assert!(opened(&out));
    assert!(blows(&out, c).is_empty());
    assert!(w.world.npcs[&DOG].creature.mark.is_none());

    let (mut w, _, id) = arena(3, 0);
    w.world.npcs.get_mut(&DOG).unwrap().creature.next_swing = u64::MAX;
    w.world.afflict(id.0, DOG, stun);
    assert!(!opened(&w.step(1)), "nothing was being wound up");
}

#[test]
fn what_is_open_reels_is_always_hit_and_harder() {
    let (mut w, c, id) = arena(9, 0);
    // Hopeless odds, so that only the opening can land them.
    let npc = w.world.npcs.get_mut(&DOG).unwrap();
    if let Some(fight) = npc.scene.life.fight.as_mut() {
        fight.defence = 99;
        fight.armour = 10_000;
    }
    let mut landed = 0;
    let mut most = 0;
    for _ in 0..80 {
        w.world.open(DOG, id.0);
        let home = w.world.npcs[&DOG].pos;
        for (attacker, _, damage, kind) in kinds(&w.step(6), c) {
            assert_eq!(attacker, id.0, "it does not act");
            assert_eq!(kind, HitKind::Hit);
            landed += 1;
            most = most.max(damage);
        }
        assert_eq!(w.world.npcs[&DOG].pos, home);
    }
    assert!(landed >= 15, "{landed}");
    // Bare hands at level 1 do 9 at most.
    assert!((10..=13).contains(&most), "{most}");
}

fn play(seed: u64) -> u64 {
    let (mut w, c, _) = arena(seed, 0);
    for round in 0..6 {
        until_told(&mut w);
        w.step(8);
        w.send(
            c,
            if round % 2 == 0 {
                ClientMessage::Parry
            } else {
                ClientMessage::Dodge
            },
        );
        w.step(10);
    }
    w.world.digest()
}

#[test]
fn the_same_answers_make_the_same_fight() {
    assert_eq!(play(4), play(4));
}

/// The shipped Shove, from someone new, does what its card says.
#[test]
fn a_shove_breaks_a_tell() {
    let mut opened_by = 0;
    for seed in 1..=12 {
        let (mut w, c, id) = arena(seed, 1);
        let shove = id_of("ability.shove");
        let def = content().defs.abilities["ability.shove"].clone();
        w.world.abilities.insert(shove, def);
        until_told(&mut w);
        w.world.players.get_mut(&id).unwrap().creature.ready_at = 0;
        w.send(c, ClientMessage::UseAbility { ability: shove });
        let out = w.step(2);
        if opened(&out) {
            opened_by += 1;
            let rest = w.step(u32::try_from(TELL).unwrap());
            assert!(blows(&rest, c).is_empty(), "the blow still came");
        }
    }
    assert!(opened_by >= 8, "{opened_by} of 12");
}
