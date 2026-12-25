#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::combat_tests::{DOG, FISH, HOME, attack, dog, health, kinds, scene, swings, t};
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use shared::combat::AbilityKind;
use shared::content::{AbilityDef, BleedDef, GuardDef};
use shared::protocol::{ClientMessage, Effect, HitKind, ServerMessage};
use shared::stats::StatId;

const HAYMAKER: u32 = 1;
const ONE_TWO: u32 = 3;
const GASH: u32 = 4;
const BRACE: u32 = 5;
const HOBBLE: u32 = 6;
const SLEDGE: u32 = 7;
const WIND: u32 = 8;
/// Level 99.
const MASTER: u32 = 13_034_431;
/// The global cooldown.
const GCD: u32 = 12;

fn ability(name: &str, kind: AbilityKind) -> AbilityDef {
    AbilityDef {
        name: name.into(),
        description: name.into(),
        kind,
        stat: Some("stat.strength".into()),
        level: 10,
        cooldown: 0,
        hits: Vec::new(),
        accuracy: 0,
        bleed: None,
        stun: 0,
        guard: None,
        heal: 0,
        charge: 0,
        sure: 0,
        around: false,
    }
}

/// Three beside us and one two tiles off, one of the three a guard: a sweep strikes the two that can be fought, once each.
#[test]
fn a_sweep_strikes_each_neighbour_once_and_no_guard() {
    let mut scene = scene(tough());
    let one = scene.npcs[0].clone();
    let at = |x: i32, y: i32, guard: bool| {
        let mut npc = one.clone();
        npc.pos = t(HOME.0 + x, HOME.1 + y);
        if let Some(fight) = npc.life.fight.as_mut() {
            fight.guard = guard;
            fight.speed = 200;
        }
        npc
    };
    scene.npcs = vec![
        at(0, 0, false),
        at(-2, 0, false),
        at(-1, 1, true),
        at(1, 0, false),
    ];
    let sweep = AbilityDef {
        around: true,
        ..hitting("Sweep", AbilityKind::Basic, &[80])
    };
    scene.abilities = [(9, sweep)].into();
    let cfg = WorldConfig {
        autosave_ticks: 0,
        dev: true,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let (c, id) = beside(&mut w);
    attack(&mut w, c);
    w.step(1);
    let near: Vec<u32> = w
        .world
        .npcs
        .iter()
        .filter(|(_, n)| (n.pos.x - (HOME.0 - 1)).abs() == 1)
        .map(|(&npc, _)| npc)
        .collect();
    assert_eq!(near.len(), 2);
    press(&mut w, c, 9);
    let mut struck: Vec<u32> = swings(&w.step(GCD), c)
        .into_iter()
        .filter(|s| s.0 == id.0)
        .map(|s| s.1)
        .collect();
    struck.sort_unstable();
    assert_eq!(struck, near);
    assert_eq!(adrenaline(&w, id), 2 + 10, "one press, one reward");
}

/// An ability that all but never misses.
fn hitting(name: &str, kind: AbilityKind, hits: &[u32]) -> AbilityDef {
    AbilityDef {
        hits: hits.to_vec(),
        accuracy: 1_000_000,
        ..ability(name, kind)
    }
}

fn abilities() -> BTreeMap<u32, AbilityDef> {
    use AbilityKind::{Basic, Threshold, Ultimate};
    [
        (HAYMAKER, hitting("Haymaker", Basic, &[130])),
        (
            ONE_TWO,
            AbilityDef {
                cooldown: 8,
                ..hitting("One-two", Basic, &[70, 70])
            },
        ),
        (
            GASH,
            AbilityDef {
                bleed: Some(BleedDef {
                    percent: 100,
                    beats: 10,
                }),
                ..hitting("Gash", Basic, &[80])
            },
        ),
        (
            BRACE,
            AbilityDef {
                cooldown: 25,
                guard: Some(GuardDef {
                    percent: 50,
                    beats: 5,
                }),
                ..ability("Brace", Basic)
            },
        ),
        (
            HOBBLE,
            AbilityDef {
                stun: 5,
                ..hitting("Hobble", Threshold, &[100])
            },
        ),
        (SLEDGE, hitting("Sledge", Threshold, &[250])),
        (
            WIND,
            AbilityDef {
                heal: 35,
                ..ability("Second wind", Ultimate)
            },
        ),
    ]
    .into()
}

/// A dog that outlasts the test.
fn tough() -> Fight {
    Fight {
        health: 100_000,
        ..dog()
    }
}

fn world(fight: Fight, seed: u64) -> TestWorld {
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        clinics: vec![t(30, 30)],
        dev: true,
        ..WorldConfig::default()
    };
    let mut scene = scene(fight);
    scene.abilities = abilities();
    TestWorld::with_scene(cfg, open_map(), scene)
}

/// A level 99 fighter standing next to the dog.
fn beside(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let skills = [
        StatId::ATTACK,
        StatId::STRENGTH,
        StatId::DEFENCE,
        StatId::CONSTITUTION,
    ];
    let skills: Vec<(u8, u32)> = skills.iter().map(|s| (s.index() as u8, MASTER)).collect();
    let c = w.join_with_skills(&skills);
    w.step(1);
    w.tele(c, HOME.0 - 1, HOME.1);
    (c, w.world.player_for(c).unwrap())
}

/// The same, with the first swing just made.
fn fighting(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let (c, id) = beside(w);
    attack(w, c);
    w.step(1);
    (c, id)
}

fn press(w: &mut TestWorld, c: ConnId, ability: u32) {
    w.send(c, ClientMessage::UseAbility { ability });
}

/// Damage of each swing `by` made.
fn hits(out: &[Outbound], c: ConnId, by: u32) -> Vec<u32> {
    let swings = swings(out, c).into_iter();
    swings.filter(|s| s.0 == by).map(|s| s.2).collect()
}

/// The tick offsets, from 1, on which `by` swung during the next `n` ticks.
fn swing_ticks(w: &mut TestWorld, c: ConnId, by: u32, n: u32) -> Vec<u32> {
    (1..=n)
        .filter(|_| !hits(&w.step(1), c, by).is_empty())
        .collect()
}

fn adrenaline(w: &TestWorld, id: PlayerId) -> u8 {
    w.world.players[&id].adrenaline
}

fn set_adrenaline(w: &mut TestWorld, id: PlayerId, to: u8) {
    w.world.players.get_mut(&id).unwrap().adrenaline = to;
}

fn refusals(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::AbilityRefused { why, .. } => Some(why.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_press_just_after_a_swing_waits_out_the_global_cooldown() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, HAYMAKER);
    assert_eq!(swing_ticks(&mut w, c, id.0, GCD), [GCD]);
    assert_eq!(adrenaline(&w, id), 2 + 10);
}

#[test]
fn the_ability_restarts_the_swing_timer() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, HAYMAKER);
    w.step(GCD);
    // Unarmed swings every 4 beats, counted from the ability.
    assert_eq!(swing_ticks(&mut w, c, id.0, 24), [24]);
}

#[test]
fn only_the_latest_press_waits() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, HAYMAKER);
    w.step(1);
    press(&mut w, c, ONE_TWO);
    let out = w.step(GCD);
    // One swing of the auto's tick is behind us; these are the two of the second press.
    assert_eq!(hits(&out, c, id.0).len(), 2);
    assert_eq!(w.world.players[&id].queued, None);
}

#[test]
fn a_press_with_nothing_to_fight_is_refused() {
    let mut w = world(tough(), 1);
    let (c, id) = beside(&mut w);
    press(&mut w, c, HAYMAKER);
    let out = w.step(1);
    assert_eq!(refusals(&out), ["You are not fighting anything."]);
    assert_eq!(w.world.players[&id].queued, None);
}

#[test]
fn a_press_is_refused_without_the_level() {
    let mut w = world(tough(), 1);
    let c = w.join();
    w.step(1);
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    w.step(1);
    press(&mut w, c, HAYMAKER);
    assert_eq!(refusals(&w.step(1)), ["Needs Strength 10."]);
}

#[test]
fn out_of_a_fight_what_cannot_be_used_yet_is_refused() {
    let mut w = world(tough(), 1);
    let (c, id) = beside(&mut w);
    press(&mut w, c, WIND);
    assert_eq!(refusals(&w.step(1)), ["Needs 100% adrenaline."]);
    press(&mut w, c, BRACE);
    w.step(1);
    press(&mut w, c, BRACE);
    assert_eq!(refusals(&w.step(1)), ["Not ready yet."]);
    assert_eq!(w.world.players[&id].armed, None);
}

#[test]
fn pressing_what_is_waiting_calls_it_off() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, HAYMAKER);
    w.step(1);
    press(&mut w, c, HAYMAKER);
    w.step(1);
    assert_eq!(w.world.players[&id].queued, None);
    // The same for one that is armed.
    press(&mut w, c, SLEDGE);
    w.step(1);
    assert_eq!(w.world.players[&id].armed, Some(SLEDGE));
    press(&mut w, c, SLEDGE);
    let out = w.step(1);
    assert_eq!(w.world.players[&id].armed, None);
    assert!(refusals(&out).is_empty());
}

#[test]
fn an_armed_ability_goes_off_once_there_is_adrenaline_for_it() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 40);
    press(&mut w, c, SLEDGE);
    // Ordinary swings carry on while it waits.
    assert!(!swing_ticks(&mut w, c, id.0, 24).is_empty());
    assert_eq!(w.world.players[&id].armed, Some(SLEDGE));
    set_adrenaline(&mut w, id, 60);
    w.beats(4);
    assert_eq!(w.world.players[&id].armed, None);
    assert!(adrenaline(&w, id) < 30, "{}", adrenaline(&w, id));
}

#[test]
fn an_armed_ability_goes_off_once_its_own_wait_is_over() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, ONE_TWO);
    w.step(GCD);
    press(&mut w, c, ONE_TWO);
    assert!(refusals(&w.step(1)).is_empty());
    assert_eq!(w.world.players[&id].armed, Some(ONE_TWO));
    w.beats(5);
    assert_eq!(w.world.players[&id].armed, Some(ONE_TWO));
    w.beats(4);
    assert_eq!(w.world.players[&id].armed, None);
}

#[test]
fn what_is_ready_can_be_used_without_losing_what_is_armed() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 30);
    press(&mut w, c, SLEDGE);
    w.step(1);
    press(&mut w, c, HAYMAKER);
    w.step(GCD);
    assert_eq!(w.world.players[&id].queued, None);
    assert_eq!(w.world.players[&id].armed, Some(SLEDGE));
    // Armed goes first once it can, and what was pressed since waits behind it.
    set_adrenaline(&mut w, id, 50);
    press(&mut w, c, HAYMAKER);
    w.step(GCD);
    assert_eq!(w.world.players[&id].armed, None);
    assert_eq!(w.world.players[&id].queued, Some(HAYMAKER));
}

/// Off to the west, with the fight over on both sides.
fn let_go(w: &mut TestWorld, c: ConnId, id: PlayerId) {
    w.walk(c, HOME.0 - 8, HOME.1, true);
    w.step(1);
    w.world.players.get_mut(&id).unwrap().creature.target = None;
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = None;
}

#[test]
fn the_end_of_a_fight_disarms() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, WIND);
    w.step(1);
    assert_eq!(w.world.players[&id].armed, Some(WIND));
    let_go(&mut w, c, id);
    w.step(2);
    assert_eq!(w.world.players[&id].armed, None);
}

#[test]
fn a_press_on_the_way_there_lands_on_arrival() {
    let mut w = world(tough(), 1);
    let (c, id) = beside(&mut w);
    w.tele(c, HOME.0 - 5, HOME.1);
    attack(&mut w, c);
    press(&mut w, c, HAYMAKER);
    for _ in 0..60 {
        let out = w.step(1);
        assert!(refusals(&out).is_empty());
        if !hits(&out, c, id.0).is_empty() {
            // The first swing was the ability itself, not an ordinary one.
            assert_eq!(adrenaline(&w, id), 10);
            return;
        }
    }
    panic!("never swung");
}

#[test]
fn stepping_away_keeps_what_was_waiting_and_the_end_drops_it() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    press(&mut w, c, HAYMAKER);
    w.step(1);
    w.walk(c, HOME.0 - 6, HOME.1, false);
    w.step(1);
    assert_eq!(w.world.players[&id].queued, Some(HAYMAKER));
    let_go(&mut w, c, id);
    w.step(1);
    assert_eq!(w.world.players[&id].queued, None);
}

#[test]
fn two_hits_land_together() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    w.step(GCD);
    press(&mut w, c, ONE_TWO);
    assert_eq!(hits(&w.step(1), c, id.0).len(), 2);
}

#[test]
fn a_threshold_spends_fifty_and_an_ultimate_all() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 70);
    w.step(GCD);
    press(&mut w, c, SLEDGE);
    w.step(1);
    assert_eq!(adrenaline(&w, id), 20);

    set_adrenaline(&mut w, id, 100);
    w.world.players.get_mut(&id).unwrap().creature.health = 100;
    w.step(GCD);
    press(&mut w, c, WIND);
    w.step(1);
    assert_eq!(adrenaline(&w, id), 0);
    // 35% of 990, give or take what the dog has done since.
    assert!(health(&w, id) > 400, "{}", health(&w, id));
}

#[test]
fn a_bleed_goes_on_for_its_length_and_no_further() {
    let mut w = world(
        Fight {
            speed: 100,
            ..tough()
        },
        1,
    );
    let (c, id) = fighting(&mut w);
    w.step(GCD);
    press(&mut w, c, GASH);
    let out = w.step(1);
    assert_eq!(hits(&out, c, id.0).len(), 1);
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::Effect {
            entity: DOG,
            effect: Effect::Bleeding,
            ..
        }
    )));
    // Walk off and let go of it, so that only the bleed is left.
    let_go(&mut w, c, id);
    let out = w.beats(20);
    let parts = hits(&out, c, id.0);
    // Five parts, one every two beats, adding up to the largest ordinary hit of a level 99.
    assert_eq!(parts.len(), 5, "{parts:?}");
    assert_eq!(parts.iter().sum::<u32>(), 107);
}

#[test]
fn a_hobbled_target_cannot_swing() {
    let mut w = world(
        Fight {
            speed: 3,
            ..tough()
        },
        1,
    );
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 50);
    w.step(GCD);
    press(&mut w, c, HOBBLE);
    w.step(1);
    assert!(swing_ticks(&mut w, c, DOG, 29).is_empty());
    assert!(!swing_ticks(&mut w, c, DOG, 30).is_empty());
}

#[test]
fn bracing_halves_what_is_taken() {
    let mut w = world(
        Fight {
            strength: 99,
            accuracy: 1_000_000,
            speed: 1,
            ..tough()
        },
        1,
    );
    let (c, _) = fighting(&mut w);
    w.step(GCD);
    press(&mut w, c, BRACE);
    w.step(1);
    let guarded = hits(&w.beats(4), c, DOG);
    assert!(guarded.iter().all(|&d| d <= 54), "{guarded:?}");
    w.beats(2);
    let open = hits(&w.beats(6), c, DOG);
    assert!(open.iter().any(|&d| d > 54), "{open:?}");
}

#[test]
fn bracing_needs_no_target() {
    let mut w = world(tough(), 1);
    let (c, id) = beside(&mut w);
    press(&mut w, c, BRACE);
    let out = w.step(1);
    assert!(refusals(&out).is_empty());
    assert_eq!(adrenaline(&w, id), 10);
}

#[test]
fn what_an_ability_builds_holds_even_with_no_fight() {
    // Whichever tick of the beat it is used on.
    for wait in 0..6 {
        let mut w = world(tough(), 1);
        let (c, id) = beside(&mut w);
        w.beats(10);
        w.step(wait);
        press(&mut w, c, BRACE);
        w.step(1);
        w.beats(5);
        assert_eq!(adrenaline(&w, id), 10, "used {wait} ticks into a beat");
        w.beats(4);
        assert_eq!(adrenaline(&w, id), 0);
    }
}

#[test]
fn adrenaline_drains_once_the_fight_is_quiet() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 40);
    w.walk(c, HOME.0 - 12, HOME.1, true);
    // The dog would follow, and keep the fight going.
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = None;
    w.beats(5);
    assert_eq!(adrenaline(&w, id), 40);
    w.beats(20);
    assert_eq!(adrenaline(&w, id), 0);
}

#[test]
fn being_knocked_out_clears_adrenaline_and_the_queue() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 40);
    press(&mut w, c, HAYMAKER);
    w.step(1);
    w.world.knock_out(id);
    w.step(1);
    assert_eq!(adrenaline(&w, id), 0);
    assert_eq!(w.world.players[&id].queued, None);
}

#[test]
fn eating_holds_an_ability_back_too() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    let player = w.world.players.get_mut(&id).unwrap();
    player.inventory.add(FISH, 1, false);
    w.step(GCD);
    w.send(c, ClientMessage::Eat { slot: 0 });
    press(&mut w, c, HAYMAKER);
    assert_eq!(swing_ticks(&mut w, c, id.0, 13), [13]);
}

#[test]
fn the_same_seed_and_presses_make_the_same_fight() {
    let run = || {
        let mut w = world(tough(), 9);
        let (c, _) = fighting(&mut w);
        w.step(GCD);
        press(&mut w, c, GASH);
        w.beats(6);
        press(&mut w, c, ONE_TWO);
        w.beats(6);
        w.digest()
    };
    assert_eq!(run(), run());
}

#[test]
fn bleeding_is_told_as_damage_over_time() {
    let mut w = world(
        Fight {
            speed: 100,
            ..tough()
        },
        1,
    );
    let (c, id) = fighting(&mut w);
    w.step(GCD);
    press(&mut w, c, GASH);
    w.step(1);
    let_go(&mut w, c, id);
    let parts: Vec<_> = kinds(&w.beats(20), c)
        .into_iter()
        .filter(|s| s.0 == id.0)
        .collect();
    assert_eq!(parts.len(), 5, "{parts:?}");
    assert!(parts.iter().all(|s| s.3 == HitKind::OverTime), "{parts:?}");
}

#[test]
fn what_a_guard_takes_off_is_told_as_guarded() {
    let mut w = world(
        Fight {
            strength: 99,
            accuracy: 1_000_000,
            speed: 1,
            ..tough()
        },
        1,
    );
    let (c, _) = fighting(&mut w);
    w.step(GCD);
    press(&mut w, c, BRACE);
    w.step(1);
    let guarded: Vec<_> = kinds(&w.beats(4), c)
        .into_iter()
        .filter(|s| s.0 == DOG)
        .collect();
    assert!(!guarded.is_empty());
    assert!(
        guarded.iter().all(|s| s.3 == HitKind::Guarded),
        "{guarded:?}"
    );
    w.beats(2);
    let open: Vec<_> = kinds(&w.beats(6), c)
        .into_iter()
        .filter(|s| s.0 == DOG)
        .collect();
    assert!(open.iter().all(|s| s.3 == HitKind::Hit), "{open:?}");
}

fn auto(w: &mut TestWorld, c: ConnId, abilities: &[u32]) {
    let abilities = abilities.to_vec();
    w.send(c, ClientMessage::SetAutoAbilities { abilities });
}

#[test]
fn an_ability_set_to_auto_is_used_without_a_press() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    auto(&mut w, c, &[HAYMAKER]);
    assert_eq!(swing_ticks(&mut w, c, id.0, GCD), [GCD]);
    assert_eq!(adrenaline(&w, id), 2 + 5, "half of what a press builds");
}

#[test]
fn a_press_goes_before_what_is_on_auto() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    auto(&mut w, c, &[HAYMAKER]);
    press(&mut w, c, ONE_TWO);
    w.step(GCD);
    assert!(w.world.players[&id].cooldowns.contains_key(&ONE_TWO));
}

#[test]
fn auto_takes_the_first_in_the_list_that_is_off_its_wait() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    let far = w.world.tick + 10_000;
    let player = w.world.players.get_mut(&id).unwrap();
    player.cooldowns.insert(ONE_TWO, far);
    auto(&mut w, c, &[ONE_TWO, HAYMAKER]);
    assert_eq!(swing_ticks(&mut w, c, id.0, GCD), [GCD]);
    assert_eq!(adrenaline(&w, id), 2 + 5);
}

#[test]
fn auto_spends_no_adrenaline_while_something_is_armed() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 60);
    let far = w.world.tick + 10_000;
    let player = w.world.players.get_mut(&id).unwrap();
    player.cooldowns.insert(HOBBLE, far);
    player.armed = Some(HOBBLE);
    auto(&mut w, c, &[SLEDGE]);
    w.step(GCD + 8);
    assert!(adrenaline(&w, id) >= 60);
    assert_eq!(w.world.players[&id].armed, Some(HOBBLE));
}

#[test]
fn auto_never_heals_or_guards_and_ignores_what_does_not_exist() {
    let mut w = world(tough(), 1);
    let (c, id) = fighting(&mut w);
    set_adrenaline(&mut w, id, 100);
    auto(&mut w, c, &[WIND, BRACE, 999]);
    w.step(GCD + 8);
    let player = &w.world.players[&id];
    assert!(!player.cooldowns.contains_key(&BRACE));
    assert!(player.adrenaline >= 100);
}

/// Every blow of a run of presses (two hits, a bleed, a stun, a threshold), and what they left on the dog.
fn ability_run() -> (Vec<Vec<u32>>, u32, Vec<Effect>) {
    let mut w = world(
        Fight {
            speed: 3,
            ..tough()
        },
        7,
    );
    let (c, id) = fighting(&mut w);
    let mut blows = Vec::new();
    let mut effects = Vec::new();
    for ability in [ONE_TWO, GASH, HAYMAKER, HOBBLE, SLEDGE] {
        set_adrenaline(&mut w, id, 100);
        w.step(GCD);
        press(&mut w, c, ability);
        for _ in 0..40 {
            let out = w.step(1);
            let mine = hits(&out, c, id.0);
            if !mine.is_empty() {
                blows.push(mine);
            }
            effects.extend(out.iter().filter_map(|o| match o.msg {
                ServerMessage::Effect { effect, .. } => Some(effect),
                _ => None,
            }));
        }
    }
    let dog_health = w.world.npcs[&DOG].creature.health;
    (blows, dog_health, effects)
}

#[test]
fn a_run_of_abilities_lands_exactly_as_it_always_did() {
    let (blows, dog_health, effects) = ability_run();
    assert!(
        blows.iter().any(|b| b.len() == 2),
        "the run should include a double hit: {blows:?}"
    );
    assert!(effects.contains(&Effect::Bleeding), "{effects:?}");
    // Recorded 2026-12-24, when the global cooldown fell from 3 beats to 2. With 3 the scripts still gave the engine's own
    // recording of 2026-12-21 blow for blow.
    let gold: Vec<Vec<u32>> = vec![
        vec![30, 57],
        vec![52],
        vec![81],
        vec![22],
        vec![22, 79],
        vec![115],
        vec![21],
        vec![21],
        vec![42],
        vec![36],
        vec![93],
        vec![85],
        vec![13],
    ];
    assert_eq!(blows, gold);
    assert_eq!(dog_health, 99_026);
    assert_eq!(effects, [Effect::Bleeding, Effect::Stunned]);
}
