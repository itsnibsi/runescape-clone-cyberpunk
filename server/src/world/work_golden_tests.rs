//! Golden numbers for gathering and making (cut 5): what the game produced when salvaging, fishing, cooking and
//! fabricating were Rust, written down as plain numbers and kept true by the scripts that replace them. Seeded runs of
//! the test worlds in `gather_tests` and `make_tests`; change a number here only on purpose.
use super::gather_tests as g;
use super::make_tests as m;
use super::player::ConnId;
use crate::harness::TestWorld;
use shared::protocol::ClientMessage;
use shared::skills::{burn_chance, gather_chance};
use shared::stats::StatId;

fn fold(values: impl Iterator<Item = u64>) -> u64 {
    values.fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ v).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Everything a run said and gave: the ticks at which each message came (folded with its text), the items held, the XP
/// gained per skill and the whole world's digest.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    said: u64,
    messages: usize,
    items: Vec<(u32, usize)>,
    xp: Vec<(u8, u32)>,
    digest: u64,
}

fn text_hash(text: &str) -> u64 {
    fold(text.bytes().map(u64::from))
}

/// Step `ticks` ticks one by one, folding in every game message with the tick it came on.
fn play(w: &mut TestWorld, c: ConnId, ticks: u64, said: &mut Vec<u64>) {
    for tick in 0..ticks {
        let out = w.step(1);
        for text in g::texts(&out, c) {
            said.push(tick << 32 ^ text_hash(&text));
        }
    }
}

fn finish(w: &TestWorld, c: ConnId, said: Vec<u64>, items: &[u32]) -> Run {
    let id = w.world.player_for(c).unwrap();
    let xp = w.world.players[&id]
        .skills
        .iter()
        .enumerate()
        .filter(|&(i, &x)| {
            x != shared::stats::StatTable::shipped().start_xp(StatId(u8::try_from(i).unwrap()))
        })
        .map(|(i, &x)| (u8::try_from(i).unwrap(), x))
        .collect();
    Run {
        said: fold(said.iter().copied()),
        messages: said.len(),
        items: items.iter().map(|&i| (i, g::held(w, c, i))).collect(),
        xp,
        digest: w.world.digest(),
    }
}

fn salvaging(seed_chance: u8, turns: u64) -> Run {
    let mut w = g::world(1, seed_chance);
    let c = g::ready(&mut w);
    g::salvage(&mut w, c);
    let mut said = Vec::new();
    play(&mut w, c, 1 + turns * u64::from(g::TURN), &mut said);
    finish(&w, c, said, &[g::SCRAP, g::BAR])
}

fn fishing(seed_chance: u8, turns: u64) -> Run {
    let mut w = g::world(1, seed_chance);
    let c = g::ready(&mut w);
    g::fish(&mut w, c);
    let mut said = Vec::new();
    play(&mut w, c, 1 + turns * u64::from(g::TURN), &mut said);
    finish(&w, c, said, &[g::FISH, g::BAR])
}

fn cooking(burn: u8, fish: usize) -> Run {
    let mut w = m::world(burn);
    let c = m::carrying(&mut w, &vec![m::RAW; fish]);
    m::open(&mut w, c, m::FIRE);
    w.send(
        c,
        ClientMessage::Make {
            recipe: m::COOK,
            amount: m::ALL,
        },
    );
    let mut said = Vec::new();
    play(
        &mut w,
        c,
        1 + fish as u64 * u64::from(m::COOKING) + 2,
        &mut said,
    );
    finish(&w, c, said, &[m::RAW, m::COOKED, m::BURNT])
}

fn fabricating(scrap: usize, amount: u32) -> Run {
    let mut w = m::world(0);
    let c = m::carrying(&mut w, &vec![m::SCRAP; scrap]);
    m::open(&mut w, c, m::BENCH);
    w.send(
        c,
        ClientMessage::Make {
            recipe: m::MAKE_SHIV,
            amount,
        },
    );
    let mut said = Vec::new();
    play(
        &mut w,
        c,
        1 + scrap as u64 * u64::from(m::FABRICATE) + 2,
        &mut said,
    );
    finish(&w, c, said, &[m::SCRAP, m::SHIV])
}

#[test]
fn the_chance_of_a_catch_and_of_a_burn_at_known_levels() {
    let gather = [
        gather_chance([20, 60], 5, 5),
        gather_chance([20, 60], 15, 5),
        gather_chance([20, 60], 25, 5),
        gather_chance([20, 60], 90, 5),
        gather_chance([20, 60], 1, 5),
        gather_chance([100, 100], 1, 1),
        gather_chance([10, 90], 11, 1),
    ];
    assert_eq!(gather, GOLD_GATHER_CHANCES);
    let burn = [
        burn_chance(40, 11, 1, 1),
        burn_chance(40, 11, 6, 1),
        burn_chance(40, 11, 11, 1),
        burn_chance(40, 11, 60, 1),
        burn_chance(40, 1, 1, 1),
        burn_chance(100, 31, 16, 1),
    ];
    assert_eq!(burn, GOLD_BURN_CHANCES);
}

#[test]
fn seeded_salvaging_replays_exactly() {
    let runs = [salvaging(100, 5), salvaging(50, 20), salvaging(20, 30)];
    assert_eq!(format!("{runs:?}"), GOLD_SALVAGING);
}

#[test]
fn seeded_fishing_replays_exactly() {
    let runs = [fishing(100, 5), fishing(50, 20)];
    assert_eq!(format!("{runs:?}"), GOLD_FISHING);
}

#[test]
fn seeded_cooking_with_burns_replays_exactly() {
    let runs = [cooking(0, 5), cooking(50, 20), cooking(100, 4)];
    assert_eq!(format!("{runs:?}"), GOLD_COOKING);
}

#[test]
fn seeded_fabricating_replays_exactly() {
    let runs = [fabricating(5, 3), fabricating(4, m::ALL), fabricating(2, 5)];
    assert_eq!(format!("{runs:?}"), GOLD_FABRICATING);
}

// Recorded on 2026-12-21 from the Rust rules, which the scripts must reproduce number for number.
const GOLD_GATHER_CHANCES: [u32; 7] = [20, 40, 60, 60, 20, 100, 50];
const GOLD_BURN_CHANCES: [u32; 6] = [40, 20, 0, 0, 0, 50];
const GOLD_SALVAGING: &str = "[Run { said: 14681691954543050566, messages: 6, items: [(11, 5), (12, 1)], xp: [(0, 75)], digest: 2588805702981377893 }, Run { said: 16987318100175264383, messages: 16, items: [(11, 13), (12, 1)], xp: [(0, 195)], digest: 2143647578170219100 }, Run { said: 15766962535917403974, messages: 6, items: [(11, 5), (12, 1)], xp: [(0, 75)], digest: 1163944410681033477 }]";
const GOLD_FISHING: &str = "[Run { said: 4948232202808890447, messages: 6, items: [(13, 5), (12, 1)], xp: [(2, 75)], digest: 3274409128588459603 }, Run { said: 10866025461942804854, messages: 16, items: [(13, 13), (12, 1)], xp: [(2, 195)], digest: 6382953158871309858 }]";
const GOLD_COOKING: &str = "[Run { said: 15026972392806854312, messages: 6, items: [(15, 0), (16, 5), (17, 0)], xp: [(3, 75)], digest: 10680587457841114810 }, Run { said: 8242561959173961601, messages: 22, items: [(15, 0), (16, 8), (17, 12)], xp: [(3, 120)], digest: 4735815189916623987 }, Run { said: 316033748822487209, messages: 5, items: [(15, 0), (16, 0), (17, 4)], xp: [], digest: 1109305103216300247 }]";
const GOLD_FABRICATING: &str = "[Run { said: 12151888766989034412, messages: 4, items: [(11, 2), (13, 3)], xp: [(1, 45)], digest: 12596078054930842071 }, Run { said: 16775144589540205213, messages: 5, items: [(11, 0), (13, 4)], xp: [(1, 60)], digest: 14826903174387365959 }, Run { said: 11879465950990198774, messages: 4, items: [(11, 0), (13, 2)], xp: [(1, 30)], digest: 2864389782887557562 }]";
