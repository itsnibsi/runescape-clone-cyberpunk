//! How long a tick takes with the shipped content: standing in the market, arriving in the City, and standing in the
//! middle of it with all its people about. The server's budget is 50 ms a tick at slice scale (`docs/design/maps.md`).
#![allow(
    clippy::unwrap_used,
    clippy::cast_precision_loss,
    reason = "test code: a panic is the failure report; milliseconds for a report"
)]

use server::harness::TestWorld;
use shared::coords::TileCoord;
use std::path::PathBuf;
use std::time::Instant;

/// The most one tick may take, in milliseconds (a tick is 100).
const BUDGET_MS: f64 = 50.0;

/// Run `ticks` ticks and return (mean, worst) in milliseconds.
fn time(w: &mut TestWorld, ticks: u32) -> (f64, f64) {
    let (mut total, mut worst) = (0.0_f64, 0.0_f64);
    for _ in 0..ticks {
        let began = Instant::now();
        w.step_one();
        let ms = began.elapsed().as_secs_f64() * 1000.0;
        total += ms;
        worst = worst.max(ms);
    }
    (total / f64::from(ticks), worst)
}

#[test]
fn ticks_stay_inside_the_budget_in_the_city() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let world = server::setup::build_world(&root, 1, false).unwrap();
    let mut w = TestWorld::from_world(world);
    let conn = w.join_as("budget", TileCoord::new(32, 23, 0));
    w.step(20);
    let market = time(&mut w, 100);
    w.tele(conn, 918, 50);
    let arriving = time(&mut w, 20);
    let gate = time(&mut w, 200);
    w.tele(conn, 1004, 46);
    let middle = time(&mut w, 200);
    println!("market   mean {:.2} ms, worst {:.2} ms", market.0, market.1);
    println!(
        "arriving mean {:.2} ms, worst {:.2} ms",
        arriving.0, arriving.1
    );
    println!("gate     mean {:.2} ms, worst {:.2} ms", gate.0, gate.1);
    println!("middle   mean {:.2} ms, worst {:.2} ms", middle.0, middle.1);
    // Debug builds run the beat's NPC work ten times slower; the budget is about the release server.
    if !cfg!(debug_assertions) {
        for (what, (mean, worst)) in [
            ("market", market),
            ("arriving", arriving),
            ("gate", gate),
            ("middle", middle),
        ] {
            assert!(
                mean < 10.0 && worst < BUDGET_MS,
                "{what}: mean {mean:.1} ms, worst {worst:.1} ms is over budget"
            );
        }
    }
}

#[test]
#[ignore = "a probe: prints which ticks are slow"]
fn which_ticks_are_slow() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let world = server::setup::build_world(&root, 1, false).unwrap();
    let mut w = TestWorld::from_world(world);
    let _conn = w.join_as("probe", TileCoord::new(32, 23, 0));
    for tick in 0..700 {
        let began = Instant::now();
        w.step_one();
        let ms = began.elapsed().as_secs_f64() * 1000.0;
        if ms > 12.0 {
            println!("slow tick {tick}: {ms:.1} ms");
        }
    }
}
