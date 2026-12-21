//! Golden numbers for combat (cut 4, step 1): what the game produces today, written down as plain numbers so that the
//! same checks hold when the formulas move to Luau. Tables and seeded fights; change a number here only on purpose.
use super::combat_tests::{self, DOG, attack, dog, joined, killer, kinds, world_with};
use super::scene::Fight;
use super::*;
use crate::script::{ScriptHost, read_sources};
use shared::combat::{Levels, combat_level, hit_chance_permille, max_hit, share, xp_for_damage};
use shared::content::Content;
use shared::protocol::HitKind;
use shared::stats::StatId;

/// A fold of many values into one number, so that a big grid is one line to compare.
fn fold(values: impl Iterator<Item = u64>) -> u64 {
    values.fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ v).wrapping_mul(0x0100_0000_01b3)
    })
}

#[test]
fn hit_chances_at_known_levels_and_gear() {
    let at = |a, acc, d, arm| hit_chance_permille(a, acc, d, arm);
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
    let grid = (0..=99u8).step_by(9).flat_map(|a| {
        (0..=99u8).step_by(11).flat_map(move |d| {
            [0, 40, 400].into_iter().flat_map(move |acc| {
                [0, 60, 600].map(|arm| u64::from(hit_chance_permille(a, acc, d, arm)))
            })
        })
    });
    assert_eq!(fold(grid), GOLD_HIT_GRID);
}

#[test]
fn damage_xp_levels_and_shares_at_known_values() {
    let hits = [(1, 0), (10, 0), (10, 20), (50, 60), (99, 100), (99, 500)];
    assert_eq!(hits.map(|(s, w)| max_hit(s, w)), GOLD_MAX_HITS);
    let damage = [0, 1, 2, 3, 7, 10, 25, 100, 274];
    assert_eq!(damage.map(xp_for_damage), GOLD_XP);
    let levels = |attack, strength, defence, constitution, ranged| Levels {
        attack,
        strength,
        defence,
        constitution,
        ranged,
    };
    let mixed = [
        levels(1, 1, 1, 10, 1),
        levels(30, 30, 20, 40, 1),
        levels(1, 1, 60, 70, 99),
        levels(99, 99, 99, 99, 99),
    ];
    assert_eq!(mixed.map(combat_level), GOLD_COMBAT_LEVELS);
    let shares: Vec<u32> = (0..3).map(|i| share(10, 3, 2, i)).collect();
    assert_eq!(shares, GOLD_SHARES);
}

/// One whole seeded fight against `fight`: every swing of both sides, how it ended, and the XP it paid.
struct Record {
    swings: Vec<(bool, u32, HitKind)>,
    player_health: u32,
    dog_health: Option<u32>,
    xp: [u32; 4],
}

/// The game's own scripts, as shipped: the swing formulas are in them.
/// The shipped scripts and the id the shipped content gives the combat style variable.
pub(super) fn shipped_scripts() -> (ScriptHost, u32) {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let sources = read_sources(&root).unwrap();
    let style = content.ids.id("var.combat_style").unwrap();
    (ScriptHost::load(&sources, &content).unwrap(), style)
}

fn record(seed: u64, fight: Fight, style: Option<u8>, beats: u32, scripted: bool) -> Record {
    let mut w = world_with(fight, seed);
    let (c, id) = joined(&mut w);
    if scripted {
        // Loading scripts starts timers, which roll dice; the fight under test must start from the same stream.
        let rng = w.world.rng;
        let (host, style_var) = shipped_scripts();
        w.world.set_scripts(host);
        w.world.rng = rng;
        // The scripts name the style variable by the shipped content's id; the test world gave it its own.
        if let Some(info) = w.world.var_info.remove(&combat_tests::STYLE) {
            w.world.var_info.insert(style_var, info);
        }
        w.world.combat_style = Some(style_var);
    }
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
    for scripted in [false, true] {
        let got = [1u64, 2, 3].map(|seed| {
            let r = record(
                seed,
                Fight {
                    health: 60,
                    ..dog()
                },
                None,
                40,
                scripted,
            );
            (
                totals(&r),
                r.player_health,
                r.dog_health,
                r.xp,
                digest_of(&r),
            )
        });
        assert_eq!(got, GOLD_DOG_FIGHTS, "scripted: {scripted}");
    }
}

#[test]
fn a_seeded_fight_in_another_style_trains_the_other_skills() {
    for scripted in [false, true] {
        let r = record(
            4,
            Fight {
                health: 60,
                ..dog()
            },
            Some(3),
            40,
            scripted,
        );
        let got = (totals(&r), r.xp, digest_of(&r));
        assert_eq!(got, GOLD_CONTROLLED, "scripted: {scripted}");
    }
}

#[test]
fn a_seeded_fight_with_a_killer_ends_in_a_knock_out() {
    for scripted in [false, true] {
        let r = record(1, killer(), None, 30, scripted);
        let got = (totals(&r), r.player_health, r.dog_health, digest_of(&r));
        assert_eq!(got, GOLD_KILLER, "scripted: {scripted}");
    }
}

// Recorded from the Rust formulas on 2026-12-21. Change one only on purpose.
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
const GOLD_DOG_FIGHTS: [DogFight; 3] = [
    (
        (10, 10, 2, 42),
        58,
        Some(58),
        [1, 0, 0, 1],
        15_393_366_674_452_491_054,
    ),
    (
        (10, 10, 28, 31),
        69,
        Some(32),
        [11, 0, 0, 16],
        14_548_583_912_724_821_569,
    ),
    (
        (10, 10, 3, 36),
        64,
        Some(57),
        [1, 0, 0, 2],
        17_920_060_920_733_765_318,
    ),
];
const GOLD_CONTROLLED: ((usize, usize, u32, u32), [u32; 4], u64) =
    ((10, 10, 32, 24), [7, 5, 1, 19], 11_971_782_986_804_165_508);
const GOLD_KILLER: ((usize, usize, u32, u32), u32, Option<u32>, u64) =
    ((2, 2, 0, 100), 100, Some(20), 4_996_701_718_661_662_833);

/// What eating says and does, with the engine's own rules and with the shipped script: the same.
#[test]
fn a_meal_heals_and_says_the_same_with_and_without_the_script() {
    use super::combat_tests::{FISH, game_messages, t};
    let meal = |scripted: bool, health: u32| {
        let mut w = world_with(dog(), 1);
        let c = w.join_carrying(t(32, 32), &[(0, FISH, 1)]);
        w.step(1);
        if scripted {
            let (host, _) = shipped_scripts();
            w.world.set_scripts(host);
        }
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
    for health in [50, 90, 100] {
        assert_eq!(meal(true, health), meal(false, health), "at {health}");
    }
    assert_eq!(meal(true, 90).0, ["You eat the fish. It heals 10."]);
    assert_eq!(meal(true, 100).0, ["You eat the fish."]);
}
