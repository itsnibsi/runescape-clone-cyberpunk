//! Server-side route benchmark: `bench_route [--content <dir>] [--json]`. A player is put at each stop on the way from the
//! Junction to Pleasant Acres on the real content, walks a little with every creature alive, and every tick is timed.
//! Run it with `--release` for figures that mean anything. Exit code 1 if a leg's slowest tick is over the 50 ms budget.
#![forbid(unsafe_code)]

use server::harness::TestWorld;
use server::setup::build_world;
use shared::commands::PLACES;
use shared::protocol::ClientMessage;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// The most a tick may take on the server (`CLAUDE.md`: tick under 50 ms at slice scale).
const BUDGET: Duration = Duration::from_millis(50);
const STOPS: [&str; 4] = ["junction", "cokeworks", "highway", "acres"];
/// Ticks to settle after arriving, and to walk once there.
const SETTLE: u32 = 20;
const WALK: u32 = 60;

struct Leg {
    name: &'static str,
    ticks: Vec<Duration>,
    stages: Vec<String>,
}

fn percentile(sorted: &[Duration], per_cent: usize) -> Duration {
    sorted
        .get((sorted.len() * per_cent / 100).min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or_default()
}

fn run(root: &std::path::Path) -> Result<Vec<Leg>, String> {
    let mut w = TestWorld::from_world(build_world(root, 1, true)?);
    let conn = w.join();
    w.step(2);
    let mut legs = Vec::new();
    for name in STOPS {
        let &(_, x, y, _) = PLACES
            .iter()
            .find(|p| p.0 == name)
            .ok_or_else(|| format!("no place {name}"))?;
        w.tele(conn, x, y);
        let mut ticks = Vec::new();
        let _ = w.world.take_stage_report();
        for i in 0..SETTLE + WALK {
            if i == SETTLE {
                w.send(
                    conn,
                    ClientMessage::WalkTo {
                        x: x + 12,
                        y,
                        run: false,
                    },
                );
            }
            let started = Instant::now();
            w.step_one();
            ticks.push(started.elapsed());
        }
        legs.push(Leg {
            name,
            ticks,
            stages: w.world.take_stage_report().unwrap_or_default(),
        });
    }
    Ok(legs)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let content = args
        .iter()
        .position(|a| a == "--content")
        .and_then(|at| args.get(at + 1))
        .map_or_else(|| PathBuf::from("content"), PathBuf::from);
    let json = args.iter().any(|a| a == "--json");
    let legs = match run(&content) {
        Ok(legs) => legs,
        Err(why) => {
            eprintln!("bench_route: {why}");
            return ExitCode::from(2);
        }
    };
    let micros = |d: Duration| u64::try_from(d.as_micros()).unwrap_or(u64::MAX);
    let mut over = false;
    let mut report = Vec::new();
    for leg in &legs {
        let mut sorted = leg.ticks.clone();
        sorted.sort();
        let total: Duration = sorted.iter().sum();
        let worst = sorted.last().copied().unwrap_or_default();
        over |= worst > BUDGET;
        report.push(serde_json::json!({
            "stop": leg.name,
            "ticks": sorted.len(),
            "avg_us": micros(total / u32::try_from(sorted.len().max(1)).unwrap_or(1)),
            "p99_us": micros(percentile(&sorted, 99)),
            "max_us": micros(worst),
            "budget_us": micros(BUDGET),
            "within_budget": worst <= BUDGET,
            "stages": leg.stages,
        }));
        if !json {
            println!(
                "{:<10} avg {:>6} us   p99 {:>6} us   max {:>6} us   {}",
                leg.name,
                micros(total / u32::try_from(sorted.len().max(1)).unwrap_or(1)),
                micros(percentile(&sorted, 99)),
                micros(worst),
                if worst <= BUDGET { "ok" } else { "OVER BUDGET" }
            );
        }
    }
    if json {
        println!("{}", serde_json::Value::Array(report));
    }
    if over {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
