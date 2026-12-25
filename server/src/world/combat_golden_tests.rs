//! Golden numbers for combat (cut 4): what the game produced when its rules were Rust, written down as plain numbers
//! and kept true by the scripts that replaced them. Tables and seeded fights; change a number here only on purpose.
//!
//! The tables are asked of the shipped scripts (`ScriptHost::formula`) and the fights are played in a world that runs
//! them, as every test world does (`harness::install_combat_scripts`).
use super::combat_tests::{
    DOG, FISH, attack, dog, game_messages, joined, killer, kinds, t, world_with,
};
use super::scene::Fight;
use super::*;
use crate::script::{ScriptHost, read_sources};
use shared::combat::{Levels, combat_level, max_hit, style_strength};
use shared::content::Content;
use shared::protocol::HitKind;
use shared::stats::StatId;

/// A fold of many values into one number, so that a big grid is one line to compare.
fn fold(values: impl Iterator<Item = u64>) -> u64 {
    values.fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ v).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The game's own scripts, as shipped, to ask for formulas.
fn shipped() -> ScriptHost {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    ScriptHost::load(&read_sources(&root).unwrap(), &content).unwrap()
}

#[test]
fn every_formula_the_engine_asks_for_is_bound_by_the_shipped_scripts() {
    assert_eq!(shipped().unbound_formulas(), [] as [&str; 0]);
}

#[test]
fn hit_chances_at_known_levels_and_gear() {
    let host = shipped();
    let at = |a: i64, acc: i64, d: i64, arm: i64| {
        u32::try_from(host.formula("hit_chance", &[a, acc, d, arm]).unwrap()).unwrap()
    };
    let table = [
        at(1, 0, 1, 0),
        at(10, 0, 10, 0),
        at(30, 20, 30, 20),
        at(60, 40, 30, 20),
        at(5, 0, 30, 20),
        at(99, 200, 1, 0),
        at(1, 0, 99, 200),
        at(40, 100, 40, 300),
    ];
    assert_eq!(table, GOLD_HIT_CHANCES);
    let grid = (0..=99i64).step_by(9).flat_map(|a| {
        (0..=99i64).step_by(11).flat_map(move |d| {
            [0, 40, 400]
                .into_iter()
                .flat_map(move |acc| [0, 60, 600].map(|arm| (a, acc, d, arm)))
        })
    });
    let grid = grid.map(|(a, acc, d, arm)| u64::from(at(a, acc, d, arm)));
    assert_eq!(fold(grid), GOLD_HIT_GRID);
}

#[test]
fn damage_and_combat_levels_at_known_values() {
    let host = shipped();
    let hits = [(1, 0), (10, 0), (10, 20), (50, 60), (99, 100), (99, 500)];
    let got = hits.map(|(s, w)| host.formula("max_hit", &[s, w]).unwrap());
    assert_eq!(got.map(|n| u32::try_from(n).unwrap()), GOLD_MAX_HITS);
    let mixed = [
        [1, 1, 1, 10, 1],
        [30, 30, 20, 40, 1],
        [1, 1, 60, 70, 99],
        [99, 99, 99, 99, 99],
    ];
    let got = mixed.map(|l| host.formula("combat_level", &l).unwrap());
    assert_eq!(got.map(|n| u32::try_from(n).unwrap()), GOLD_COMBAT_LEVELS);
}

/// The client shows what a weapon or a creature is worth with its own copy of two formulas (`shared::combat`, used by
/// `client-ext`), because it runs no scripts. The scripts are the game's; this keeps the copy honest.
#[test]
fn the_clients_display_copy_agrees_with_the_scripts() {
    let host = shipped();
    for strength in (1..=99u8).step_by(7) {
        for damage in [0u32, 1, 20, 64, 100, 500] {
            let script = host
                .formula("max_hit", &[strength.into(), damage.into()])
                .unwrap();
            assert_eq!(
                i64::from(max_hit(strength, damage)),
                script,
                "{strength} {damage}"
            );
        }
    }
    for style in 0..=5u8 {
        for (gun, range, what) in [(false, 0, 1), (true, 7, 0)] {
            let script = host
                .formula("style_bonus", &[style.into(), range, what])
                .unwrap();
            assert_eq!(
                i64::from(style_strength(style, gun)),
                script,
                "{style} {gun}"
            );
        }
    }
    for level in (1..=99u8).step_by(14) {
        for ranged in [1u8, 50, 99] {
            let levels = Levels {
                attack: level,
                strength: level,
                defence: 99 - level + 1,
                constitution: level.max(10),
                ranged,
            };
            let args = [
                levels.attack,
                levels.strength,
                levels.defence,
                levels.constitution,
                levels.ranged,
            ]
            .map(i64::from);
            let script = host.formula("combat_level", &args).unwrap();
            assert_eq!(i64::from(combat_level(levels)), script, "{levels:?}");
        }
    }
}

/// What a blow of `damage` teaches a fresh character who trains `style`, in `(attack, strength, defence,
/// constitution)`, through the real `deal` event and the shipped XP script.
fn taught(damage: u32, style: u8) -> [u32; 4] {
    let mut w = world_with(
        Fight {
            health: 100_000,
            ..dog()
        },
        1,
    );
    let (c, id) = joined(&mut w);
    w.send(c, ClientMessage::SetCombatStyle { style });
    w.step(1);
    let xp =
        |w: &super::super::harness::TestWorld, s: StatId| w.world.players[&id].skills[s.index()];
    let before = [
        StatId::ATTACK,
        StatId::STRENGTH,
        StatId::DEFENCE,
        StatId::CONSTITUTION,
    ]
    .map(|s| xp(&w, s));
    w.world.raise_deal(id.0, DOG, damage);
    let after = [
        StatId::ATTACK,
        StatId::STRENGTH,
        StatId::DEFENCE,
        StatId::CONSTITUTION,
    ]
    .map(|s| xp(&w, s));
    [0, 1, 2, 3].map(|i| after[i] - before[i])
}

#[test]
fn xp_for_damage_at_known_values() {
    let damage = [0, 1, 2, 3, 7, 10, 25, 100, 274];
    let got = damage.map(|d| {
        let t = taught(d, 0);
        (t[0], t[3])
    });
    assert_eq!(got, GOLD_XP);
}

#[test]
fn controlled_shares_the_odd_points_between_all_three() {
    // 25 damage is 10 points, which three skills split 3, 3 and 4 in some order.
    let t = taught(25, 3);
    assert_eq!(t[0] + t[1] + t[2], 10);
    let mut shares = [t[0], t[1], t[2]];
    shares.sort_unstable();
    assert_eq!(shares, GOLD_SHARES);
    assert_eq!(t[3], 13);
}

/// One whole seeded fight against `fight`: every swing of both sides, how it ended, and the XP it paid.
struct Record {
    swings: Vec<(bool, u32, HitKind)>,
    player_health: u32,
    dog_health: Option<u32>,
    xp: [u32; 4],
}

fn record(seed: u64, fight: Fight, style: Option<u8>, beats: u32) -> Record {
    let mut w = world_with(fight, seed);
    let (c, id) = joined(&mut w);
    if let Some(style) = style {
        w.send(c, ClientMessage::SetCombatStyle { style });
        w.step(1);
    }
    attack(&mut w, c);
    let mut swings = Vec::new();
    for _ in 0..beats {
        for (attacker, _, damage, kind) in kinds(&w.beat(), c) {
            swings.push((attacker == id.0, damage, kind));
        }
    }
    let xp = |s: StatId| w.world.players[&id].skills[s.index()];
    let base = shared::stats::StatTable::shipped().start_xp(StatId::CONSTITUTION);
    Record {
        swings,
        player_health: w.world.players[&id].creature.health,
        dog_health: w.world.npcs.get(&DOG).map(|n| n.creature.health),
        xp: [
            xp(StatId::ATTACK),
            xp(StatId::STRENGTH),
            xp(StatId::DEFENCE),
            xp(StatId::CONSTITUTION) - base,
        ],
    }
}

fn digest_of(record: &Record) -> u64 {
    let kind = |k: HitKind| match k {
        HitKind::Hit => 1,
        HitKind::Miss => 2,
        HitKind::Guarded => 3,
        HitKind::Sure => 4,
        _ => 9,
    };
    fold(
        record
            .swings
            .iter()
            .map(|&(mine, damage, k)| u64::from(mine) << 40 | u64::from(damage) << 8 | kind(k)),
    )
}

/// `(player swings, dog swings, damage the player dealt, damage the dog dealt)`.
fn totals(record: &Record) -> (usize, usize, u32, u32) {
    let mine = record.swings.iter().filter(|s| s.0);
    let theirs = record.swings.iter().filter(|s| !s.0);
    (
        mine.clone().count(),
        theirs.clone().count(),
        mine.map(|s| s.1).sum(),
        theirs.map(|s| s.1).sum(),
    )
}

#[test]
fn a_seeded_fight_with_a_dog_replays_exactly() {
    let got = [1u64, 2, 3].map(|seed| {
        let r = record(
            seed,
            Fight {
                health: 60,
                ..dog()
            },
            None,
            40,
        );
        (
            totals(&r),
            r.player_health,
            r.dog_health,
            r.xp,
            digest_of(&r),
        )
    });
    assert_eq!(got, GOLD_DOG_FIGHTS);
}

#[test]
fn a_seeded_fight_in_another_style_trains_the_other_skills() {
    let r = record(
        4,
        Fight {
            health: 60,
            ..dog()
        },
        Some(3),
        40,
    );
    let got = (totals(&r), r.xp, digest_of(&r));
    assert_eq!(got, GOLD_CONTROLLED);
}

#[test]
fn a_seeded_fight_with_a_killer_ends_in_a_knock_out() {
    let r = record(1, killer(), None, 30);
    let got = (totals(&r), r.player_health, r.dog_health, digest_of(&r));
    assert_eq!(got, GOLD_KILLER);
}

// Recorded on 2026-12-21 from the Rust formulas, which the scripts reproduce number for number. Change one only on purpose.
const GOLD_HIT_CHANCES: [u32; 8] = [499, 499, 499, 775, 130, 990, 10, 225];
const GOLD_HIT_GRID: u64 = 929_763_546_222_401_712;
const GOLD_MAX_HITS: [u32; 6] = [9, 18, 23, 112, 274, 942];
const GOLD_XP: [(u32, u32); 9] = [
    (0, 0),
    (0, 1),
    (1, 1),
    (1, 2),
    (3, 4),
    (4, 5),
    (10, 13),
    (40, 53),
    (110, 146),
];
const GOLD_COMBAT_LEVELS: [u32; 4] = [3, 34, 96, 113];
const GOLD_SHARES: [u32; 3] = [3, 3, 4];
type DogFight = ((usize, usize, u32, u32), u32, Option<u32>, [u32; 4], u64);
// The fights again on 2026-12-25, when styles began to help: Accurate adds 3 levels of Attack.
const GOLD_DOG_FIGHTS: [DogFight; 3] = [
    (
        (10, 10, 18, 28),
        72,
        Some(42),
        [7, 0, 0, 10],
        8_290_795_602_085_227_652,
    ),
    (
        (10, 10, 28, 31),
        69,
        Some(32),
        [11, 0, 0, 16],
        14_548_583_912_724_821_569,
    ),
    (
        (10, 10, 19, 45),
        55,
        Some(41),
        [8, 0, 0, 11],
        4_050_826_684_080_622_251,
    ),
];
const GOLD_CONTROLLED: ((usize, usize, u32, u32), [u32; 4], u64) =
    ((10, 10, 31, 13), [6, 4, 2, 17], 7_291_789_110_478_247_347);
const GOLD_KILLER: ((usize, usize, u32, u32), u32, Option<u32>, u64) =
    ((1, 1, 0, 100), 100, Some(20), 805_664_979_332_637_303);

/// What eating says and does.
#[test]
fn a_meal_heals_and_says_what_it_healed() {
    let meal = |health: u32| {
        let mut w = world_with(dog(), 1);
        let c = w.join_carrying(t(32, 32), &[(0, FISH, 1)]);
        w.step(1);
        let id = w.world.player_for(c).unwrap();
        w.world.players.get_mut(&id).unwrap().creature.health = health;
        w.send(c, ClientMessage::Eat { slot: 0 });
        let out = w.step(1);
        (
            game_messages(&out, c),
            w.world.players[&id].creature.health,
            w.world.players[&id].inventory.get(0).is_none(),
        )
    };
    assert_eq!(
        meal(50),
        (vec!["You eat the fish. It heals 30.".to_string()], 80, true)
    );
    assert_eq!(
        meal(90),
        (
            vec!["You eat the fish. It heals 10.".to_string()],
            100,
            true
        )
    );
    assert_eq!(
        meal(100),
        (vec!["You eat the fish.".to_string()], 100, true)
    );
}
