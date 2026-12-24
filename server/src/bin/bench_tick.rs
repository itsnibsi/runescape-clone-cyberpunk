//! Load benchmark for the tick: `bench_tick [--content <dir>] [--players 1,50,200,500] [--npcs 100] [--ticks 200]
//! [--seed 1] [--area 120] [--activity 10] [--steering 0] [--online] [--json]`. Run it with `--release`; see `docs/tech/performance.md`.
//! Exit code 1 if any run's p99 tick is over the 50 ms budget.
#![forbid(unsafe_code)]

use server::loadtest::{Load, run, table};
use std::path::PathBuf;
use std::process::ExitCode;

const BUDGET_US: u64 = 50_000;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|at| args.get(at + 1))
    };
    let num = |name: &str, default: u64| get(name).and_then(|v| v.parse().ok()).unwrap_or(default);
    let content = get("--content").map_or_else(|| PathBuf::from("content"), PathBuf::from);
    let counts: Vec<usize> = get("--players")
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 50, 200, 500]);
    let json = args.iter().any(|a| a == "--json");
    let mut over = false;
    let mut report = Vec::new();
    for players in counts {
        let load = Load {
            players,
            npcs: usize::try_from(num("--npcs", 100)).unwrap_or(100),
            ticks: u32::try_from(num("--ticks", 200)).unwrap_or(200),
            seed: num("--seed", 1),
            area: i32::try_from(num("--area", 120)).unwrap_or(120),
            activity: num("--activity", 10),
            steering: num("--steering", 0),
            online: args.iter().any(|a| a == "--online"),
            ..Load::default()
        };
        let r = match run(&content, &load) {
            Ok(r) => r,
            Err(why) => {
                eprintln!("bench_tick: {why}");
                return ExitCode::from(2);
            }
        };
        over |= r.tick.p99 > BUDGET_US;
        if json {
            let st = |s: &server::loadtest::Stats| serde_json::json!({"mean": s.mean, "p95": s.p95, "p99": s.p99, "max": s.max});
            let groups: serde_json::Map<String, serde_json::Value> = r
                .groups
                .iter()
                .map(|(n, s)| ((*n).to_string(), st(s)))
                .collect();
            report.push(serde_json::json!({
                "players": players, "npcs": r.npcs_total, "ticks": load.ticks, "seed": load.seed,
                "stages": groups, "tick": st(&r.tick), "encode": st(&r.encode),
                "messages_per_tick": r.messages_per_tick, "bytes_per_tick": r.bytes_per_tick,
                "pathfinds_per_tick": r.pathfinds_per_tick, "digest": format!("{:016x}", r.digest), "out_hash": format!("{:016x}", r.out_hash),
                "within_budget": r.tick.p99 <= BUDGET_US,
            }));
        } else {
            println!("{}", table(&r));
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
