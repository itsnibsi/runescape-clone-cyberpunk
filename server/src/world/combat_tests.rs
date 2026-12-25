#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::combat::wake_at;
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{Drop, Fight, ItemInfo, NpcLife, Scene, SceneNpc, VarInfo};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use crate::script::CombatStat;
use shared::content::GearDef;
use shared::protocol::{ClientMessage, HitKind, ServerMessage};
use shared::stats::{StatId, StatTable};

pub(super) const DOG: u32 = 1;
pub(super) const BONE: u32 = 100;
pub(super) const FISH: u32 = 101;
const CLUB: u32 = 102;
pub(super) const HOME: (i32, i32) = (35, 32);

pub(super) fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// The variable holding the chosen combat style.
pub(super) const STYLE: u32 = 500;
/// The one holding whether they strike back when struck.
const RETALIATE: u32 = 501;

pub(super) fn dog() -> Fight {
    Fight {
        health: 20,
        attack: 3,
        strength: 3,
        defence: 2,
        accuracy: 0,
        damage: 0,
        armour: 0,
        speed: 4,
        leash: 6,
        respawn: 10,
        sight: 0,
        level: 3,
        guard: false,
        each: false,
        mends: 0,
        always: vec![Drop {
            item: BONE,
            count: [1, 1],
            weight: 1,
        }],
        main: Vec::new(),
        nothing: 0,
    }
}

pub(super) fn item(name: &str) -> ItemInfo {
    ItemInfo {
        name: name.into(),
        stackable: false,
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

pub(super) fn scene(fight: Fight) -> Scene {
    let dog = SceneNpc {
        when: None,
        npc: 9,
        name: "Dog".into(),
        pos: t(HOME.0, HOME.1),
        size: 1,
        options: vec!["Attack".into()],
        life: NpcLife {
            fight: Some(fight),
            ..NpcLife::default()
        },
    };
    let club = ItemInfo {
        wear: Some(gear_slot("main_hand")),
        gear: Some(GearDef {
            accuracy: 0,
            damage: 40,
            armour: 0,
            speed: 3,
            range: 0,
        }),
        ..item("club")
    };
    let fish = ItemInfo {
        heal: 30,
        implant: None,
        charge: 0,
        ..item("fish")
    };
    Scene {
        npcs: vec![dog],
        items: [(BONE, item("bone")), (FISH, fish), (CLUB, club)].into(),
        combat_style: Some(STYLE),
        auto_retaliate: Some(RETALIATE),
        vars: [(STYLE, "combat_style", 0), (RETALIATE, "auto_retaliate", 1)]
            .map(|(id, name, default)| {
                let name = name.into();
                let sync = true;
                (
                    id,
                    VarInfo {
                        name,
                        default,
                        sync,
                    },
                )
            })
            .into(),
        ..Scene::default()
    }
}

pub(super) fn world_with(fight: Fight, seed: u64) -> TestWorld {
    world_with_clinics(fight, seed, vec![t(30, 30)])
}

fn world_with_clinics(fight: Fight, seed: u64, clinics: Vec<TileCoord>) -> TestWorld {
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        clinics,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene(fight))
}

pub(super) fn joined(w: &mut TestWorld) -> (ConnId, PlayerId) {
    let c = w.join();
    w.step(1);
    (c, w.world.player_for(c).unwrap())
}

pub(super) fn attack(w: &mut TestWorld, c: ConnId) {
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity: DOG,
            option: 0,
            run: false,
        },
    );
}

/// `(attacker, target, damage)` of every swing in `out`.
pub(super) fn swings(out: &[Outbound], conn: ConnId) -> Vec<(u32, u32, u32)> {
    let all = kinds(out, conn).into_iter();
    all.map(|(attacker, target, damage, _)| (attacker, target, damage))
        .collect()
}

/// `(attacker, target, damage, kind)` of every swing in `out`. The server never sends the plain `Hit` any more.
pub(super) fn kinds(out: &[Outbound], conn: ConnId) -> Vec<(u32, u32, u32, HitKind)> {
    assert!(
        !out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Hit { .. })),
        "a plain Hit was sent"
    );
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::HitKinded {
                attacker,
                target,
                damage,
                kind,
            } => Some((attacker, target, damage, kind)),
            _ => None,
        })
        .collect()
}

pub(super) fn healths(out: &[Outbound], conn: ConnId) -> Vec<(u32, u32, u32)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::Health {
                entity,
                current,
                max,
            } => Some((entity, current, max)),
            _ => None,
        })
        .collect()
}

pub(super) fn health(w: &TestWorld, id: PlayerId) -> u32 {
    w.world.players[&id].creature.health
}

#[test]
fn a_new_character_has_level_10_constitution_and_full_health() {
    let mut w = world_with(dog(), 1);
    let (_, id) = joined(&mut w);
    assert_eq!(w.world.level(id, StatId::CONSTITUTION), 10);
    assert_eq!(health(&w, id), 100);
}

#[test]
fn a_saved_health_comes_back_and_a_save_holds_it() {
    let mut w = world_with(dog(), 1);
    let c = w.join();
    w.join_with_health(40);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert_eq!(health(&w, id), 100);
    let other = w.world.player_for(ConnId(2)).unwrap();
    assert_eq!(health(&w, other), 40);
    let save = save_of(&w.world.players[&other]);
    assert_eq!(save.snapshot().pools, [(7, 40)]);
    assert!(save_of(&w.world.players[&id]).snapshot().pools.is_empty());
}

#[test]
fn attacking_walks_up_and_swings_on_arrival() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    attack(&mut w, c);
    let out = w.beats(6);
    let mine: Vec<_> = swings(&out, c)
        .into_iter()
        .filter(|s| s.0 == id.0)
        .collect();
    assert!(!mine.is_empty());
    assert_eq!(mine[0].1, DOG);
    assert_eq!(w.pos(c), t(HOME.0 - 1, HOME.1));
}

#[test]
fn the_dog_hits_back_only_once_it_is_hit() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    let quiet = w.beats(10);
    assert!(swings(&quiet, c).is_empty());
    attack(&mut w, c);
    let out = w.beats(20);
    let back = swings(&out, c)
        .into_iter()
        .any(|s| s.0 == DOG && s.1 == id.0);
    assert!(back, "{:?}", swings(&out, c));
}

#[test]
fn swings_come_on_the_weapon_speed() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        3,
    );
    let (c, id) = joined(&mut w);
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    let out = w.beats(20);
    let mine = swings(&out, c).into_iter().filter(|s| s.0 == id.0).count();
    // Unarmed is one swing every 4 beats: at the start, then 4, 8, 12, 16.
    assert_eq!(mine, 5);
}

#[test]
fn a_club_swings_faster_than_bare_hands() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        3,
    );
    let c = w.join_wearing(&[(gear_slot("main_hand") as u8, CLUB)]);
    w.step(1);
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    let id = w.world.player_for(c).unwrap();
    let out = w.step(73);
    let mine = swings(&out, c).into_iter().filter(|s| s.0 == id.0).count();
    // Speed 3 beats is 18 ticks: at the start, then 3, 6, 9 and 12 beats on.
    assert_eq!(mine, 5);
}

/// Fight until the dog is gone or `beats` pass.
pub(super) fn fight_to_the_end(w: &mut TestWorld, c: ConnId, beats: u32) -> Vec<Outbound> {
    let mut all = Vec::new();
    for _ in 0..beats {
        all.extend(w.beat());
        if !w.world.npcs.contains_key(&DOG) {
            break;
        }
        let _ = c;
    }
    all
}

#[test]
fn a_kill_pays_xp_once_and_drops_once() {
    let mut w = world_with(Fight { health: 3, ..dog() }, 5);
    let (c, id) = joined(&mut w);
    attack(&mut w, c);
    let out = fight_to_the_end(&mut w, c, 100);
    assert!(!w.world.npcs.contains_key(&DOG), "the dog should be dead");
    let xp = |skill: StatId| w.world.players[&id].skills[skill.index()];
    assert!(
        xp(StatId::ATTACK) > 0
            && xp(StatId::CONSTITUTION) > StatTable::shipped().start_xp(StatId::CONSTITUTION)
    );
    let dropped: Vec<_> = w.world.ground.values().map(|l| l.stack).collect();
    assert_eq!(dropped.len(), 1);
    assert_eq!((dropped[0].item, dropped[0].count), (BONE, 1));
    let kills = healths(&out, c)
        .iter()
        .filter(|h| h.0 == DOG && h.1 == 0)
        .count();
    assert_eq!(kills, 1);
    let audit = w.world.drain_audit();
    assert!(
        audit
            .iter()
            .any(|a| a.item == BONE && a.reason == "npc_drop")
    );
    // Nothing more happens afterwards.
    let later = w.beats(3);
    assert!(swings(&later, c).is_empty());
    assert_eq!(w.world.ground.len(), 1);
}

#[test]
fn damage_only_pays_for_what_was_left_to_take() {
    let mut w = world_with(Fight { health: 3, ..dog() }, 5);
    let (c, id) = joined(&mut w);
    attack(&mut w, c);
    let out = fight_to_the_end(&mut w, c, 100);
    let dealt: u32 = swings(&out, c)
        .iter()
        .filter(|s| s.0 == id.0)
        .map(|s| s.2)
        .sum();
    assert!(dealt >= 3);
    // 3 health taken at most, so at most 1 XP at 4 per 10.
    assert!(w.world.players[&id].skills[StatId::ATTACK.index()] <= 1);
}

#[test]
fn the_dog_comes_back_at_home_after_its_respawn_time() {
    let mut w = world_with(Fight { health: 3, ..dog() }, 5);
    let (c, _) = joined(&mut w);
    attack(&mut w, c);
    fight_to_the_end(&mut w, c, 100);
    assert!(!w.world.npcs.contains_key(&DOG));
    w.beats(8);
    assert!(!w.world.npcs.contains_key(&DOG));
    w.beats(4);
    let back = &w.world.npcs[&DOG];
    assert_eq!(back.pos, t(HOME.0, HOME.1));
    assert_eq!(back.creature.health, 3);
    assert_eq!(back.creature.target, None);
}

#[test]
fn eating_heals_costs_the_food_and_delays_the_next_swing() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        3,
    );
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[(0, FISH, 2)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 50;
    w.send(c, ClientMessage::Eat { slot: 0 });
    let out = w.step(1);
    assert_eq!(health(&w, id), 80);
    assert!(healths(&out, c).contains(&(id.0, 80, 100)));
    let left = w.world.players[&id].inventory.get(0).unwrap();
    assert_eq!(left.count, 1);
    let saves = w.world.drain_saves();
    assert!(
        saves
            .iter()
            .any(|s| s.audit.iter().any(|a| a.reason == "eat"))
    );
    // The swing that would have fallen at once now waits three beats.
    attack(&mut w, c);
    let out = w.step(17);
    assert!(swings(&out, c).iter().all(|s| s.0 != id.0));
    let out = w.step(2);
    assert!(swings(&out, c).iter().any(|s| s.0 == id.0));
}

#[test]
fn food_is_eaten_at_full_health_and_says_so_without_a_fuss() {
    let mut w = world_with(dog(), 1);
    let c = w.join_carrying(t(32, 32), &[(0, FISH, 1)]);
    w.step(1);
    w.send(c, ClientMessage::Eat { slot: 0 });
    let out = w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert!(w.world.players[&id].inventory.get(0).is_none());
    assert_eq!(health(&w, id), 100);
    assert_eq!(game_messages(&out, c), ["You eat the fish."]);
    assert!(healths(&out, c).is_empty());
}

#[test]
fn eating_names_the_food_as_it_is_spoken_of() {
    let mut w = world_with(dog(), 1);
    w.world.item_info.get_mut(&FISH).unwrap().name = "cooked_canal_fish".into();
    let c = w.join_carrying(t(32, 32), &[(0, FISH, 1)]);
    w.step(1);
    w.send(c, ClientMessage::Eat { slot: 0 });
    let out = w.step(1);
    assert_eq!(game_messages(&out, c), ["You eat the canal fish."]);
}

#[test]
fn eating_says_what_it_healed() {
    let mut w = world_with(dog(), 1);
    let c = w.join_carrying(t(32, 32), &[(0, FISH, 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 90;
    w.send(c, ClientMessage::Eat { slot: 0 });
    let out = w.step(1);
    assert_eq!(game_messages(&out, c), ["You eat the fish. It heals 10."]);
}

/// Health lowered just now, as by a hit.
fn hurt(w: &mut TestWorld, id: PlayerId, to: u32) {
    let tick = w.world.tick;
    let c = &mut w.world.players.get_mut(&id).unwrap().creature;
    c.health = to;
    c.last_fight = tick;
}

pub(super) fn game_messages(out: &[Outbound], conn: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A world whose safe zone covers x 0..=34, so the dog at x 35 stands outside it.
fn zoned_world(seed: u64) -> TestWorld {
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        zones: shared::zones::parse(
            "[[zone]]
kind = \"safe\"
min = [0, 0]
max = [34, 60]
",
        )
        .unwrap(),
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene(dog()))
}

#[test]
fn health_comes_back_fast_in_a_safe_zone() {
    let mut w = zoned_world(1);
    let (_, id) = joined(&mut w);
    hurt(&mut w, id, 10);
    w.step(6 * 6 - 1);
    assert_eq!(health(&w, id), 10);
    w.step(6 * 4 + 1);
    assert_eq!(health(&w, id), 50);
    w.step(6 * 10);
    assert_eq!(health(&w, id), 100);
}

#[test]
fn no_regeneration_while_a_fight_goes_on() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            speed: 100,
            ..dog()
        },
        1,
    );
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 50;
    attack(&mut w, c);
    for _ in 0..6 * 30 {
        w.step(1);
        assert!(health(&w, id) <= 50, "healed during a fight");
    }
}

#[test]
fn nothing_starts_a_fight_inside_a_safe_zone() {
    let mut w = zoned_world(1);
    let c = w.join_carrying(t(34, 32), &[]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    attack(&mut w, c);
    let out = w.step(6 * 6);
    assert!(swings(&out, c).is_empty());
    assert_eq!(w.world.players[&id].creature.target, None);
    assert!(
        game_messages(&out, c)
            .iter()
            .any(|m| m.contains("can't fight here"))
    );
}

#[test]
fn something_that_is_not_food_is_not_eaten() {
    let mut w = world_with(dog(), 1);
    let c = w.join_carrying(t(32, 32), &[(0, BONE, 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 10;
    w.send(c, ClientMessage::Eat { slot: 0 });
    w.step(1);
    assert_eq!(health(&w, id), 10);
    assert_eq!(w.world.players[&id].inventory.get(0).unwrap().count, 1);
}

#[test]
fn being_knocked_out_wakes_you_at_the_clinic_with_full_health() {
    let killer = Fight {
        attack: 99,
        strength: 99,
        damage: 500,
        accuracy: 500,
        ..dog()
    };
    let mut w = world_with(killer, 1);
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[(0, FISH, 3)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    attack(&mut w, c);
    for _ in 0..60 {
        w.beat();
        if w.pos(c) == t(30, 30) {
            break;
        }
    }
    assert_eq!(w.pos(c), t(30, 30));
    assert_eq!(health(&w, id), 100);
    let me = &w.world.players[&id];
    assert_eq!(me.creature.target, None);
    // What was carried waits where they fell.
    assert_eq!(me.inventory.get(0), None);
    let cache = me.cache.as_ref().unwrap();
    assert_eq!(
        (cache.position, cache.items[0].count),
        (t(HOME.0 - 1, HOME.1), 3)
    );
    // And the dog has let go.
    w.beats(6);
    assert_eq!(w.world.npcs[&DOG].creature.target, None);
}

/// A dog that does nothing and cannot move, and someone beside it, fighting it.
fn beside_a_stunned_dog() -> (TestWorld, ConnId, PlayerId) {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        3,
    );
    let (c, id) = joined(&mut w);
    let dog = w.world.npcs.get_mut(&DOG).unwrap();
    dog.creature.stunned_until = u64::MAX;
    dog.busy = 1_000_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    w.beats(2);
    assert_eq!(w.world.players[&id].creature.target, Some(DOG));
    (w, c, id)
}

#[test]
fn a_step_away_before_the_fight_has_begun_calls_it_off() {
    let mut w = world_with(dog(), 3);
    let (c, id) = joined(&mut w);
    w.world.npcs.get_mut(&DOG).unwrap().creature.stunned_until = u64::MAX;
    w.tele(c, HOME.0 - 6, HOME.1);
    attack(&mut w, c);
    w.step(2);
    w.walk(c, HOME.0 - 8, HOME.1, false);
    w.beats(8);
    assert_eq!(w.pos(c), t(HOME.0 - 8, HOME.1));
    assert_eq!(w.world.players[&id].creature.target, None);
}

#[test]
fn stepping_about_in_a_fight_replays_the_same() {
    let play = || {
        let mut w = world_with(
            Fight {
                health: 60,
                ..dog()
            },
            9,
        );
        let (c, _) = joined(&mut w);
        attack(&mut w, c);
        for n in 0..10 {
            w.beats(3);
            w.walk(c, HOME.0 - 2 - n % 3, HOME.1 + n % 2, true);
        }
        w.beats(5);
        w.digest()
    };
    assert_eq!(play(), play());
}

#[test]
fn a_creature_that_gave_up_heals_while_idle() {
    let mut w = world_with(dog(), 1);
    let _ = joined(&mut w);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 2;
    w.beats(12);
    assert_eq!(w.world.npcs[&DOG].creature.health, 20);
}

fn play(seed: u64) -> u64 {
    let mut w = world_with(
        Fight {
            health: 60,
            ..dog()
        },
        seed,
    );
    let (c, _) = joined(&mut w);
    attack(&mut w, c);
    w.beats(40);
    w.digest()
}

#[test]
fn the_same_seed_gives_the_same_fight() {
    assert_eq!(play(7), play(7));
    assert_ne!(play(7), play(8));
}

#[test]
fn nobody_can_be_attacked_who_is_not_in_sight() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    w.tele(c, 90, 90);
    w.step(1);
    attack(&mut w, c);
    let out = w.beats(10);
    assert!(swings(&out, c).is_empty());
    assert_eq!(w.world.players[&id].creature.target, None);
}

#[test]
fn someone_on_the_way_to_a_creature_that_dies_stops_walking() {
    let mut w = world_with(Fight { health: 3, ..dog() }, 5);
    let (near, _) = joined(&mut w);
    let far = w.join();
    w.step(1);
    w.tele(far, 20, 32);
    w.step(1);
    attack(&mut w, near);
    w.send(
        far,
        ClientMessage::InteractNpc {
            entity: DOG,
            option: 0,
            run: false,
        },
    );
    w.beats(1);
    let far_id = w.world.player_for(far).unwrap();
    assert!(w.world.players[&far_id].pending.is_some());
    fight_to_the_end(&mut w, near, 100);
    w.step(1);
    let me = &w.world.players[&far_id];
    assert!(me.pending.is_none() && me.path.is_empty());
}

/// Fight the dog to the end in `style` and return the XP in `(Attack, Strength, Defence, Constitution)`.
fn trained_by(styles: &[u8]) -> (u32, u32, u32, u32) {
    let mut w = world_with(dog(), 3);
    let (c, id) = joined(&mut w);
    for &style in styles {
        w.send(c, ClientMessage::SetCombatStyle { style });
        w.step(1);
    }
    attack(&mut w, c);
    fight_to_the_end(&mut w, c, 200);
    let xp = |s: StatId| w.world.players[&id].skills[s.index()];
    (
        xp(StatId::ATTACK),
        xp(StatId::STRENGTH),
        xp(StatId::DEFENCE),
        xp(StatId::CONSTITUTION) - StatTable::shipped().start_xp(StatId::CONSTITUTION),
    )
}

#[test]
fn a_new_fighter_trains_attack() {
    let (attack, strength, defence, constitution) = trained_by(&[]);
    assert!(attack > 0 && constitution > attack);
    assert_eq!((strength, defence), (0, 0));
}

#[test]
fn the_chosen_style_decides_which_skill_hits_train() {
    let (attack, strength, defence, constitution) = trained_by(&[1]);
    assert!(strength > 0 && constitution > strength);
    assert_eq!((attack, defence), (0, 0));
    let (attack, strength, defence, _) = trained_by(&[2]);
    assert!(defence > 0);
    assert_eq!((attack, strength), (0, 0));
    let (attack, strength, _, _) = trained_by(&[1, 0]);
    assert!(attack > 0 && strength == 0);
}

#[test]
fn controlled_shares_the_xp_between_all_three() {
    let (alone, ..) = trained_by(&[0]);
    let (attack, strength, defence, _) = trained_by(&[3]);
    assert_eq!(attack + strength + defence, alone);
    assert!(attack > 0 && strength > 0 && defence > 0);
}

#[test]
fn an_unknown_style_changes_nothing() {
    let (attack, strength, defence, _) = trained_by(&[1, 4, 200]);
    assert!(strength > 0);
    assert_eq!((attack, defence), (0, 0));
}

#[test]
fn the_client_is_told_the_style_it_chose() {
    let mut w = world_with(dog(), 3);
    let (c, _) = joined(&mut w);
    // The scripts name the style variable by the shipped content's id, and the harness moves the scene's to it.
    let style = w.world.combat_style.unwrap();
    w.send(c, ClientMessage::SetCombatStyle { style: 2 });
    let told = w.step(2);
    assert!(told.iter().any(|o| o.conn == c
        && matches!(&o.msg, ServerMessage::Vars { values } if values.contains(&(style, 2)))));
}

fn long_fight(w: &mut TestWorld, c: ConnId) -> Vec<(u32, u32, u32, HitKind)> {
    attack(w, c);
    kinds(&w.beats(60), c)
}

#[test]
fn a_swing_that_misses_is_a_miss_and_one_that_lands_is_a_hit() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        1,
    );
    let (c, id) = joined(&mut w);
    let mine: Vec<_> = long_fight(&mut w, c)
        .into_iter()
        .filter(|s| s.0 == id.0)
        .collect();
    let misses = mine.iter().filter(|s| s.3 == HitKind::Miss).count();
    let hits = mine.iter().filter(|s| s.3 == HitKind::Hit).count();
    assert!(misses > 0 && hits > 0, "{mine:?}");
    assert!(mine.iter().all(|s| (s.3 == HitKind::Miss) <= (s.2 == 0)));
    assert!(
        mine.iter()
            .all(|s| s.3 == HitKind::Miss || s.3 == HitKind::Hit)
    );
}

#[test]
fn a_sure_hit_is_told_as_one_and_only_once() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        1,
    );
    let (c, id) = joined(&mut w);
    w.world.players.get_mut(&id).unwrap().creature.sure_until = u64::MAX;
    let mine: Vec<_> = long_fight(&mut w, c)
        .into_iter()
        .filter(|s| s.0 == id.0)
        .collect();
    assert_eq!(mine[0].3, HitKind::Sure, "{mine:?}");
    assert!(mine[1..].iter().all(|s| s.3 != HitKind::Sure), "{mine:?}");
}

pub(super) fn killer() -> Fight {
    Fight {
        attack: 99,
        strength: 99,
        damage: 500,
        accuracy: 500,
        ..dog()
    }
}

/// Where a player knocked out beside the dog wakes, with these clinics.
fn wakes_at(clinics: Vec<TileCoord>) -> TileCoord {
    let mut w = world_with_clinics(killer(), 1, clinics.clone());
    let c = w.join_carrying(t(HOME.0 - 1, HOME.1), &[]);
    w.step(1);
    attack(&mut w, c);
    for _ in 0..60 {
        w.beat();
        if clinics.contains(&w.pos(c)) {
            break;
        }
    }
    w.pos(c)
}

#[test]
fn being_knocked_out_wakes_you_at_the_nearest_clinic() {
    let (far, near) = (t(30, 30), t(HOME.0 + 2, HOME.1 + 2));
    assert_eq!(wakes_at(vec![far, near]), near);
    assert_eq!(wakes_at(vec![near, far]), near);
    assert_eq!(wakes_at(vec![far]), far);
}

#[test]
fn clinics_the_same_distance_away_always_pick_the_same_one() {
    // Three tiles from the fall, either side.
    let (a, b) = (t(HOME.0 - 4, HOME.1), t(HOME.0 + 2, HOME.1));
    assert_eq!(wakes_at(vec![a, b]), wakes_at(vec![b, a]));
}

#[test]
fn wake_at_prefers_the_same_level_then_the_nearest_then_the_spawn() {
    let spawn = t(1, 1);
    let up = |x, y| TileCoord::new(x, y, 1);
    let from = t(10, 10);
    assert_eq!(wake_at(&[], spawn, from), spawn);
    // A far clinic on the same level beats a near one on another.
    assert_eq!(wake_at(&[up(11, 10), t(40, 10)], spawn, from), t(40, 10));
    // With none on the level, the nearest anywhere.
    assert_eq!(wake_at(&[up(50, 10), up(12, 10)], spawn, from), up(12, 10));
}

/// Dogs on these tiles, all set on one player who stands still.
fn pack(map: CollisionMap, player: TileCoord, dogs: &[TileCoord]) -> TestWorld {
    let fight = Fight {
        leash: 30,
        attack: 0,
        strength: 0,
        ..dog()
    };
    let mut s = scene(fight);
    let one = s.npcs[0].clone();
    s.npcs = dogs
        .iter()
        .map(|&pos| SceneNpc { pos, ..one.clone() })
        .collect();
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, s);
    let (_, id) = joined(&mut w);
    w.world.players.get_mut(&id).unwrap().pos = player;
    for npc in w.world.npcs.values_mut() {
        npc.creature.target = Some(id.0);
    }
    w
}

#[test]
fn a_pack_spreads_out_round_the_player() {
    let mut w = pack(open_map(), t(30, 40), &[t(36, 40), t(37, 40), t(38, 40)]);
    for _ in 0..200 {
        w.step_one();
        let tiles: BTreeSet<_> = w.world.npcs.values().map(|n| (n.pos.x, n.pos.y)).collect();
        assert_eq!(tiles.len(), 3);
    }
    for npc in w.world.npcs.values() {
        let off = (npc.pos.x - 30).abs().max((npc.pos.y - 40).abs());
        assert_eq!(off, 1, "{:?}", npc.pos);
    }
}

#[test]
fn in_a_narrow_passage_the_second_waits_until_the_first_is_gone() {
    let mut map = open_map();
    for x in 28..=42 {
        map.set(t(x, 39), CollisionFlags::BLOCKED);
        map.set(t(x, 41), CollisionFlags::BLOCKED);
    }
    map.set(t(29, 40), CollisionFlags::BLOCKED);
    let mut w = pack(map, t(30, 40), &[t(34, 40), t(36, 40)]);
    let ids: Vec<u32> = w.world.npcs.keys().copied().collect();
    w.step(200);
    assert_eq!(w.world.npcs[&ids[0]].pos, t(31, 40));
    assert_eq!(w.world.npcs[&ids[1]].pos, t(32, 40));
    w.world.npcs.remove(&ids[0]);
    w.step(100);
    assert_eq!(w.world.npcs[&ids[1]].pos, t(31, 40));
}

#[test]
fn a_respawn_waits_until_its_tile_is_free() {
    let mut w = world_with(dog(), 1);
    let npc = w.world.npcs.remove(&DOG).unwrap();
    let mut other = npc.clone();
    other.creature.target = None;
    w.world.npcs.insert(9000, other);
    w.world.respawning.push(combat::Respawn {
        at: 0,
        id: DOG,
        npc,
    });
    w.step(5);
    assert!(!w.world.npcs.contains_key(&DOG));
    w.world.npcs.remove(&9000);
    w.step(5);
    assert!(w.world.npcs.contains_key(&DOG));
}

#[test]
fn health_comes_back_slowly_away_from_a_fight() {
    let mut w = world_with(dog(), 1);
    let (_, id) = joined(&mut w);
    hurt(&mut w, id, 50);
    // One percent of 100 every ten beats, once it has been quiet for six.
    w.step(6 * 30);
    assert_eq!(health(&w, id), 53);
}

#[test]
fn walking_off_ends_the_fight_and_a_click_goes_back_to_it() {
    let (mut w, c, id) = beside_a_stunned_dog();
    let to = t(HOME.0 - 5, HOME.1);
    w.walk(c, to.x, to.y, true);
    w.step(1);
    assert_eq!(w.world.players[&id].creature.target, None);
    let out = w.beats(12);
    assert_eq!(w.pos(c), to);
    assert!(swings(&out, c).is_empty());
    // Nor does it start again by itself when the dog, which does nothing, stands beside them.
    w.world.npcs.get_mut(&DOG).unwrap().pos = t(to.x + 1, to.y);
    assert!(swings(&w.beats(8), c).is_empty());
    w.world.npcs.get_mut(&DOG).unwrap().pos = t(HOME.0, HOME.1);
    attack(&mut w, c);
    let out = w.beats(12);
    assert_eq!(w.pos(c), t(HOME.0 - 1, HOME.1));
    assert!(swings(&out, c).iter().any(|s| s.0 == id.0));
}

/// Someone who sets off from beside the dog, and how far behind them it is when they arrive.
fn left_behind(run: bool) -> i32 {
    let fight = Fight {
        health: 100_000,
        leash: 20,
        ..dog()
    };
    let mut w = world_with(fight, 3);
    let (c, id) = joined(&mut w);
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    w.beats(2);
    assert_eq!(w.world.npcs[&DOG].creature.target, Some(id.0));
    w.walk(c, HOME.0 - 21, HOME.1, run);
    w.beats(if run { 10 } else { 20 });
    assert_eq!(w.world.npcs[&DOG].creature.target, Some(id.0));
    w.world.npcs[&DOG].pos.x - w.pos(c).x
}

#[test]
fn a_creature_walks_after_you_so_running_gets_away() {
    let ran = left_behind(true);
    assert!((9..=13).contains(&ran), "{ran}");
    let walked = left_behind(false);
    assert!((1..=2).contains(&walked), "{walked}");
}

#[test]
fn whoever_runs_far_enough_is_given_up_on() {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        3,
    );
    let (c, id) = joined(&mut w);
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    attack(&mut w, c);
    w.beats(2);
    w.walk(c, HOME.0 - 26, HOME.1, true);
    w.beats(40);
    assert_eq!(w.world.npcs[&DOG].creature.target, None);
    w.beats(40);
    assert_eq!(w.world.npcs[&DOG].pos, t(HOME.0, HOME.1));
}

/// Someone who stands about beside a dog that goes for them; whether they strike back.
fn strikes_back(on: bool) -> bool {
    let fight = Fight {
        health: 100_000,
        ..dog()
    };
    let mut w = world_with(fight, 3);
    let (c, id) = joined(&mut w);
    w.send(c, ClientMessage::SetAutoRetaliate { on });
    w.step(1);
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = Some(id.0);
    let out = w.beats(12);
    assert!(swings(&out, c).iter().any(|s| s.0 == DOG));
    swings(&out, c).iter().any(|s| s.0 == id.0)
}

#[test]
fn auto_retaliate_decides_whether_a_blow_is_answered() {
    assert!(strikes_back(true));
    assert!(!strikes_back(false));
}

/// Attack, Strength and Defence in this style, with bare hands.
#[test]
fn each_style_helps_what_it_trains() {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    let mut of = |style| {
        w.send(c, ClientMessage::SetCombatStyle { style });
        w.step(1);
        [
            CombatStat::Attack,
            CombatStat::Strength,
            CombatStat::Defence,
        ]
        .map(|stat| w.world.combat_stat_of(id.0, stat))
    };
    assert_eq!(of(0), [4, 1, 1]);
    assert_eq!(of(1), [1, 4, 1]);
    assert_eq!(of(2), [1, 1, 4]);
    assert_eq!(of(3), [2, 2, 2]);
}
