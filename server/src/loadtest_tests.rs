//! The regression guard for tick cost: a small seeded load on the real content, run in every `cargo test`.
//!
//! Wall-clock limits here are deliberately far above what the code does (a debug build on a busy CI machine still has
//! 10x of room), and they use the mean over many ticks rather than the worst. Their job is to catch an order of
//! magnitude, such as interest management going back to scanning everything for everyone, not a few per cent.

use crate::loadtest::{Load, Run, run, table};
use std::path::PathBuf;

fn content() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

fn small(players: usize, area: i32) -> Run {
    let load = Load {
        players,
        npcs: 60,
        ticks: 40,
        warmup: 10,
        area,
        ..Load::default()
    };
    run(&content(), &load).expect("the benchmark runs on the real content")
}

#[test]
fn the_same_load_gives_the_same_world_and_the_same_messages() {
    let (a, b) = (small(30, 120), small(30, 120));
    assert_eq!(a.digest, b.digest);
    assert_eq!(a.out_hash, b.out_hash);
    assert!(a.messages_per_tick > 0, "the crowd does something");
}

#[test]
fn a_crowd_ticks_far_inside_the_budget() {
    // 100 players spread over a quarter of the town: 2 ms in release, ~15 ms in debug on the dev machine.
    let r = small(100, 120);
    let limit_us = if cfg!(debug_assertions) {
        250_000
    } else {
        50_000
    };
    assert!(
        r.tick.mean < limit_us,
        "mean tick {} us is over {limit_us} us\n{}",
        r.tick.mean,
        table(&r)
    );
}

#[test]
fn doubling_the_players_far_apart_does_not_quadruple_the_views() {
    // Four times the players: linear growth is 4x, a scan of everyone for everyone is 16x, and what is measured is
    // about 6x (crowds also send more to each other). 12x is the line, and a floor keeps timer noise out.
    let (few, many) = (small(60, 900), small(240, 900));
    let views = |r: &Run| {
        r.groups
            .iter()
            .find(|g| g.0 == "views")
            .map_or(0, |g| g.1.mean)
    };
    assert!(
        views(&many) < views(&few).max(200) * 12,
        "views went from {} us to {} us for 4x the players",
        views(&few),
        views(&many)
    );
}
