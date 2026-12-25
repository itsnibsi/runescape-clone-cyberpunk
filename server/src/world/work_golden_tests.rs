//! Golden numbers for gathering and making (cut 5): what the game produced when salvaging, fishing, cooking and
//! fabricating were Rust, written down as plain numbers and kept true by the scripts that replace them. Seeded runs of
//! the test worlds in `gather_tests` and `make_tests`; change a number here only on purpose.
use super::gather_tests as g;
use super::make_tests as m;
use super::player::ConnId;
use crate::harness::TestWorld;
use shared::protocol::ClientMessage;
use shared::stats::StatId;

/// How many skills there were when the goldens here were recorded.
pub(super) const RECORDED_SKILLS: usize = 9;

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

fn finish(w: &mut TestWorld, c: ConnId, said: Vec<u64>, items: &[u32]) -> Run {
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
    // Recorded when there were nine skills: one added since, still at its start, is left out.
    if let Some(player) = w.world.players.get_mut(&id) {
        player.skills.truncate(RECORDED_SKILLS);
    }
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
    finish(&mut w, c, said, &[g::SCRAP, g::BAR])
}

fn fishing(seed_chance: u8, turns: u64) -> Run {
    let mut w = g::world(1, seed_chance);
    let c = g::ready(&mut w);
    g::fish(&mut w, c);
    let mut said = Vec::new();
    play(&mut w, c, 1 + turns * u64::from(g::TURN), &mut said);
    finish(&mut w, c, said, &[g::FISH, g::BAR])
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
    finish(&mut w, c, said, &[m::RAW, m::COOKED, m::BURNT])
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
    finish(&mut w, c, said, &[m::SCRAP, m::SHIV])
}

#[test]
fn the_chance_of_a_catch_and_of_a_burn_at_known_levels() {
    let scripts = super::work_fixture::shipped(&[]);
    let ask = |formula, args: [i64; 4]| scripts.formula(formula, &args).unwrap();
    let gather = [
        [20, 60, 5, 5],
        [20, 60, 15, 5],
        [20, 60, 25, 5],
        [20, 60, 90, 5],
        [20, 60, 1, 5],
        [100, 100, 1, 1],
        [10, 90, 11, 1],
    ]
    .map(|args| ask("gather_chance", args));
    assert_eq!(gather, GOLD_GATHER_CHANCES);
    let burn = [
        [40, 11, 1, 1],
        [40, 11, 6, 1],
        [40, 11, 11, 1],
        [40, 11, 60, 1],
        [40, 1, 1, 1],
        [100, 31, 16, 1],
    ]
    .map(|args| ask("burn_chance", args));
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
// The digests alone were taken again on 2026-12-24, when run energy left the world, and on 2026-12-25, when abilities did; nothing else in them changed. The item ids and
// digests were recorded again once the Rust was deleted (the test worlds took content ids, the digest lost its work
// clock); what was said, when, how many and how much XP did not change.
const GOLD_GATHER_CHANCES: [i64; 7] = [20, 40, 60, 60, 20, 100, 50];
const GOLD_BURN_CHANCES: [i64; 6] = [40, 20, 0, 0, 0, 50];
const GOLD_SALVAGING: &str = "[Run { said: 14681691954543050566, messages: 6, items: [(2, 5), (17, 1)], xp: [(0, 75)], digest: 2373168168232994085 }, Run { said: 16987318100175264383, messages: 16, items: [(2, 13), (17, 1)], xp: [(0, 195)], digest: 17030152987360751515 }, Run { said: 15766962535917403974, messages: 6, items: [(2, 5), (17, 1)], xp: [(0, 75)], digest: 3083915156345360947 }]";
const GOLD_FISHING: &str = "[Run { said: 4948232202808890447, messages: 6, items: [(18, 5), (17, 1)], xp: [(2, 75)], digest: 14645191138806758443 }, Run { said: 10866025461942804854, messages: 16, items: [(18, 13), (17, 1)], xp: [(2, 195)], digest: 6833820543526732565 }]";
const GOLD_COOKING: &str = "[Run { said: 15026972392806854312, messages: 6, items: [(18, 0), (23, 5), (21, 0)], xp: [(3, 75)], digest: 2481655199275157588 }, Run { said: 8242561959173961601, messages: 22, items: [(18, 0), (23, 8), (21, 12)], xp: [(3, 120)], digest: 13986839533782475707 }, Run { said: 316033748822487209, messages: 5, items: [(18, 0), (23, 0), (21, 4)], xp: [], digest: 5148023438038857867 }]";
const GOLD_FABRICATING: &str = "[Run { said: 12151888766989034412, messages: 4, items: [(2, 2), (25, 3)], xp: [(1, 45)], digest: 14857018126994742768 }, Run { said: 16775144589540205213, messages: 5, items: [(2, 0), (25, 4)], xp: [(1, 60)], digest: 9201054948220438243 }, Run { said: 11879465950990198774, messages: 4, items: [(2, 0), (25, 2)], xp: [(1, 30)], digest: 2476501268104659376 }]";
