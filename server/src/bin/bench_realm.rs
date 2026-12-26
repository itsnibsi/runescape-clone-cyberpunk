//! Realm load benchmark (stage 5): spread bots across configured regions and measure per-region tick p99.
//! Usage: `bench_realm [--content <dir>] [--players 3000] [--npcs 100] [--ticks 200] [--seed 1] [--activity 10] [--json] [--smoke] [--processes]`
//! Run with `--release`. Exit code 1 if any region's p99 tick is over the 50 ms budget.
#![forbid(unsafe_code)]

use server::access::Access;
use server::loadtest::{Load, run, table};
use server::realm::runner::{RealmConfig, start_realm};
use shared::coords::TileCoord;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const BUDGET_US: u64 = 50_000;

/// Where a region's crowd stands: the ground-level anchor nearest the average centre of the
/// region's ground map squares, or the rectangle's midpoint when the region has none.
fn region_centre(
    content: &std::path::Path,
    regions: &shared::regions::RegionMap,
    def: &shared::regions::Region,
) -> TileCoord {
    let fallback = TileCoord::new(
        (def.min[0] + def.max[0]) / 2 * 64 + 32,
        (def.min[1] + def.max[1]) / 2 * 64 + 32,
        0,
    );
    let (mut sum_x, mut sum_y, mut count) = (0i64, 0i64, 0i64);
    if let Ok(entries) = std::fs::read_dir(content.join("maps")) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let Some(stem) = name.strip_suffix(".toml") else {
                continue;
            };
            if stem.contains(".L") {
                continue; // a square below/above ground, not the ground level
            }
            let Some((sx, sy)) = stem.split_once('_') else {
                continue;
            };
            let (Ok(sx), Ok(sy)) = (sx.parse::<i32>(), sy.parse::<i32>()) else {
                continue;
            };
            if def.contains_square(sx, sy) {
                sum_x += i64::from(sx * 64 + 32);
                sum_y += i64::from(sy * 64 + 32);
                count += 1;
            }
        }
    }
    if count == 0 {
        return fallback;
    }
    let (cx, cy) = (sum_x / count, sum_y / count);
    let dist2 = |a: &shared::anchors::Anchor| {
        let dx = i64::from(a.x) - cx;
        let dy = i64::from(a.y) - cy;
        dx * dx + dy * dy
    };
    shared::anchors::all()
        .iter()
        .filter(|a| a.level == 0 && !a.isolated)
        .filter(|a| regions.region_of(a.x >> 6, a.y >> 6) == Some(def.id.as_str()))
        .min_by_key(|a| dist2(a))
        .map_or(fallback, |a| a.tile())
}

fn main() -> ExitCode {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(rt) = rt else {
        eprintln!("bench_realm: cannot start tokio runtime");
        return ExitCode::from(2);
    };
    rt.block_on(run_main())
}

async fn run_main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|at| args.get(at + 1))
    };
    let num = |name: &str, default: u64| get(name).and_then(|v| v.parse().ok()).unwrap_or(default);
    let content = get("--content").map_or_else(|| PathBuf::from("content"), PathBuf::from);
    let players_total = usize::try_from(num("--players", 3000)).unwrap_or(3000);
    let npcs = usize::try_from(num("--npcs", 100)).unwrap_or(100);
    let ticks = u32::try_from(num("--ticks", 200)).unwrap_or(200);
    let seed = num("--seed", 1);
    let activity = num("--activity", 10);
    let json = args.iter().any(|a| a == "--json");
    let smoke = args.iter().any(|a| a == "--smoke");
    let processes = args.iter().any(|a| a == "--processes");

    let regions = match shared::regions::load(&content) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("bench_realm: {e}");
            return ExitCode::from(2);
        }
    };
    let defs = regions.regions();
    if defs.is_empty() {
        eprintln!("bench_realm: no regions configured in content/regions.toml");
        return ExitCode::from(2);
    }

    if smoke {
        let cfg = RealmConfig {
            content: content.clone(),
            regions: regions.clone(),
            spawn: TileCoord::new(10, 10, 0),
            tick: Duration::from_millis(100),
            seed,
            online: false,
            dev: false,
            db_path: None,
            bind: "127.0.0.1:0"
                .parse()
                .expect("loopback socket address is valid"),
            access: Access::Local,
            tls: None,
            // --processes: real `region` child processes beside this binary, not in-process tasks.
            separate_processes: processes,
            region_exe: None,
        };
        match start_realm(cfg).await {
            Ok(realm) => {
                let pids: Vec<String> = realm
                    .regions
                    .iter()
                    .map(|r| match r.child_pid {
                        Some(pid) => format!("{}=pid {pid}", r.id),
                        None => format!("{}=in-process", r.id),
                    })
                    .collect();
                eprintln!(
                    "bench_realm: realm smoke started (gate {}, {} regions: {})",
                    realm.gate_addr,
                    realm.regions.len(),
                    pids.join(", ")
                );
                // Give regions a moment to connect.
                tokio::time::sleep(Duration::from_millis(200)).await;
                realm.stop().await;
                eprintln!("bench_realm: realm smoke stopped cleanly");
            }
            Err(e) => {
                eprintln!("bench_realm: realm smoke failed: {e}");
                return ExitCode::from(2);
            }
        }
    }

    let per_region = players_total.div_ceil(defs.len());
    let mut over = false;
    let mut report = Vec::new();
    for def in defs {
        // A real place in the region: the anchor nearest the centre of its map squares. The region
        // rectangle alone is mostly empty margin (west/east centres fell in the void, stacking every
        // bot on one tile), which measured that accident instead of a 120x120 town crowd.
        let centre = region_centre(&content, &regions, def);
        let load = Load {
            players: per_region,
            npcs,
            ticks,
            seed: seed
                ^ u64::from(centre.x.unsigned_abs()).wrapping_mul(0x9e37_79b9)
                ^ u64::from(centre.y.unsigned_abs()).wrapping_mul(0x85eb_ca6b),
            area: 120,
            activity,
            online: false,
            centre: Some(centre),
            ..Load::default()
        };
        let r = match run(&content, &load) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("bench_realm: region {}: {e}", def.id);
                return ExitCode::from(2);
            }
        };
        over |= r.tick.p99 > BUDGET_US;
        if json {
            let st = |s: &server::loadtest::Stats| serde_json::json!({"mean": s.mean, "p95": s.p95, "p99": s.p99, "max": s.max});
            report.push(serde_json::json!({
                "region": def.id,
                "players": per_region,
                "centre": [centre.x, centre.y, centre.plane],
                "tick": st(&r.tick),
                "digest": format!("{:016x}", r.digest),
                "within_budget": r.tick.p99 <= BUDGET_US,
            }));
        } else {
            println!(
                "== region {} ({} players, centre {},{}) ==",
                def.id, per_region, centre.x, centre.y
            );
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
