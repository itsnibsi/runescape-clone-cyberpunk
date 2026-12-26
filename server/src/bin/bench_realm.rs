//! Realm load benchmark (stage 5): spread bots across configured regions and measure per-region tick p99.
//! Usage: `bench_realm [--content <dir>] [--players 3000] [--npcs 100] [--ticks 200] [--seed 1] [--activity 10] [--json] [--smoke] [--processes] [--socketed] [--duration 20]`
//! Run with `--release`. Exit code 1 if any region's p99 tick is over the 50 ms budget.
//! `--socketed` connects real TCP bots through the gate into the realm (use with `--processes` for separate region processes).
#![forbid(unsafe_code)]

use server::access::Access;
use server::loadtest::{Load, run, table};
use server::persist::actor::{PersistConfig, Persistence, SaveRequest};
use server::persist::snapshot::CharacterSnapshot;
use server::persist::sqlite::SqliteStore;
use server::realm::runner::{RealmConfig, start_realm};
use shared::coords::TileCoord;
use shared::protocol::{
    ClientMessage, FrameBuffer, Hello, HelloReply, LoginReply, PROTOCOL_VERSION, ServerMessage,
    decode, encode_frame,
};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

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

struct Args {
    content: PathBuf,
    players_total: usize,
    npcs: usize,
    ticks: u32,
    seed: u64,
    activity: u64,
    json: bool,
    smoke: bool,
    processes: bool,
    socketed: bool,
    duration_secs: u64,
}

fn parse_args() -> Args {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|at| args.get(at + 1))
    };
    let num = |name: &str, default: u64| get(name).and_then(|v| v.parse().ok()).unwrap_or(default);
    Args {
        content: get("--content").map_or_else(|| PathBuf::from("content"), PathBuf::from),
        players_total: usize::try_from(num("--players", 3000)).unwrap_or(3000),
        npcs: usize::try_from(num("--npcs", 100)).unwrap_or(100),
        ticks: u32::try_from(num("--ticks", 200)).unwrap_or(200),
        seed: num("--seed", 1),
        activity: num("--activity", 10),
        json: args.iter().any(|a| a == "--json"),
        smoke: args.iter().any(|a| a == "--smoke"),
        processes: args.iter().any(|a| a == "--processes"),
        socketed: args.iter().any(|a| a == "--socketed"),
        duration_secs: num("--duration", 20),
    }
}

async fn run_main() -> ExitCode {
    let args = parse_args();
    let regions = match shared::regions::load(&args.content) {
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

    if args.smoke {
        let cfg = RealmConfig {
            content: args.content.clone(),
            regions: regions.clone(),
            spawn: TileCoord::new(10, 10, 0),
            tick: Duration::from_millis(100),
            seed: args.seed,
            online: false,
            dev: false,
            db_path: None,
            bind: "127.0.0.1:0"
                .parse()
                .expect("loopback socket address is valid"),
            access: Access::Local,
            tls: None,
            // --processes: real `region` child processes beside this binary, not in-process tasks.
            separate_processes: args.processes,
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

    if args.socketed {
        return run_socketed(&args, &regions).await;
    }

    let per_region = args.players_total.div_ceil(defs.len());
    let mut over = false;
    let mut report = Vec::new();
    for def in defs {
        // A real place in the region: the anchor nearest the centre of its map squares. The region
        // rectangle alone is mostly empty margin (west/east centres fell in the void, stacking every
        // bot on one tile), which measured that accident instead of a 120x120 town crowd.
        let centre = region_centre(&args.content, &regions, def);
        let load = Load {
            players: per_region,
            npcs: args.npcs,
            ticks: args.ticks,
            seed: args.seed
                ^ u64::from(centre.x.unsigned_abs()).wrapping_mul(0x9e37_79b9)
                ^ u64::from(centre.y.unsigned_abs()).wrapping_mul(0x85eb_ca6b),
            area: 120,
            activity: args.activity,
            online: false,
            centre: Some(centre),
            ..Load::default()
        };
        let r = match run(&args.content, &load) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("bench_realm: region {}: {e}", def.id);
                return ExitCode::from(2);
            }
        };
        over |= r.tick.p99 > BUDGET_US;
        if args.json {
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
    if args.json {
        println!("{}", serde_json::Value::Array(report));
    }
    if over {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[derive(Default)]
struct BotStats {
    connected: AtomicUsize,
    welcomed: AtomicUsize,
    failed: AtomicUsize,
    disconnected: AtomicUsize,
}

async fn run_socketed(args: &Args, regions: &shared::regions::RegionMap) -> ExitCode {
    let defs = regions.regions();
    let home = &defs[0];
    let home_centre = region_centre(&args.content, regions, home);
    // Spread bots across regions (round robin) so the socketed run exercises login routing by
    // saved position and the real cross-region spread, not 3000 players piled into one region.
    let centres: Vec<TileCoord> = defs
        .iter()
        .map(|d| region_centre(&args.content, regions, d))
        .collect();
    let assignment: Vec<usize> = (0..args.players_total).map(|i| i % defs.len()).collect();

    // Pre-seed bot saves at their assigned region's centre in a temp DB. The gate routes a login
    // to the region that owns the saved position, so this makes the spread real.
    let db_dir = std::env::temp_dir().join("lastneon-bench-realm");
    let _ = std::fs::create_dir_all(&db_dir);
    let db_path = db_dir.join(format!("bench-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(db_path.with_extension("db-shm"));
    let _ = std::fs::remove_file(db_path.with_extension("db-wal"));
    if let Err(e) = seed_bot_saves(&db_path, args.players_total, &centres, &assignment).await {
        eprintln!("bench_realm: seeding saves failed: {e}");
        return ExitCode::from(2);
    }

    let cfg = RealmConfig {
        content: args.content.clone(),
        regions: regions.clone(),
        spawn: home_centre,
        tick: Duration::from_millis(100),
        seed: args.seed,
        online: true,
        dev: false,
        db_path: Some(db_path.clone()),
        bind: "127.0.0.1:0"
            .parse()
            .expect("loopback socket address is valid"),
        access: Access::Local,
        tls: None,
        separate_processes: args.processes,
        region_exe: None,
    };
    let realm = match start_realm(cfg).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("bench_realm: socketed start failed: {e}");
            let _ = std::fs::remove_file(&db_path);
            return ExitCode::from(2);
        }
    };
    let pids: Vec<String> = realm
        .regions
        .iter()
        .map(|r| match r.child_pid {
            Some(pid) => format!("{}=pid {pid}", r.id),
            None => format!("{}=in-process", r.id),
        })
        .collect();
    let spread: Vec<String> = defs
        .iter()
        .enumerate()
        .map(|(ri, d)| {
            let n = assignment.iter().filter(|&&r| r == ri).count();
            format!("{}={n}", d.id)
        })
        .collect();
    eprintln!(
        "bench_realm: socketed realm started (gate {}, {} regions: {}, spread: {})",
        realm.gate_addr,
        realm.regions.len(),
        pids.join(", "),
        spread.join(", ")
    );
    // Give region bridges a moment to connect.
    tokio::time::sleep(Duration::from_millis(300)).await;

    let stats = Arc::new(BotStats::default());
    let mut handles = Vec::with_capacity(args.players_total);
    // Stagger connections to avoid a thundering herd on the listener.
    let stagger = if args.players_total > 500 {
        Duration::from_millis(2)
    } else if args.players_total > 100 {
        Duration::from_millis(1)
    } else {
        Duration::from_millis(5)
    };
    for i in 0..args.players_total {
        let addr = realm.gate_addr;
        let stats = stats.clone();
        let name = format!("bench_{i}");
        let centre = centres[assignment[i]];
        let duration = Duration::from_secs(args.duration_secs);
        let activity = args.activity;
        let seed = args.seed ^ (i as u64).wrapping_mul(0x9e37_79b9);
        handles.push(tokio::spawn(async move {
            run_bot(addr, name, centre, duration, activity, seed, stats).await;
        }));
        if i % 25 == 0 {
            tokio::time::sleep(stagger).await;
            tokio::task::yield_now().await;
        }
    }

    // Wait for bots to finish (they run for `duration`).
    for h in handles {
        let _ = h.await;
    }

    let connected = stats.connected.load(Ordering::Relaxed);
    let welcomed = stats.welcomed.load(Ordering::Relaxed);
    let failed = stats.failed.load(Ordering::Relaxed);
    let disconnected = stats.disconnected.load(Ordering::Relaxed);
    let still_connected = welcomed.saturating_sub(disconnected);

    let report = serde_json::json!({
        "mode": "socketed",
        "players": args.players_total,
        "duration_secs": args.duration_secs,
        "separate_processes": args.processes,
        "regions": defs.len(),
        "connected": connected,
        "welcomed": welcomed,
        "failed": failed,
        "disconnected": disconnected,
        "still_connected": still_connected,
    });
    if args.json {
        println!("{report}");
    } else {
        println!("== socketed realm ==");
        println!(
            "players: {}  duration: {}s  separate processes: {}",
            args.players_total, args.duration_secs, args.processes
        );
        println!(
            "connected: {connected}  welcomed: {welcomed}  failed: {failed}  disconnected: {disconnected}  still connected: {still_connected}"
        );
        println!(
            "note: p99 tick for separate-process regions is not collected by this mode; per-region p99 was measured by the in-process load model (see performance.md)."
        );
    }

    realm.stop().await;
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(db_path.with_extension("db-shm"));
    let _ = std::fs::remove_file(db_path.with_extension("db-wal"));

    if welcomed == 0 || failed > args.players_total / 10 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

async fn run_bot(
    addr: SocketAddr,
    name: String,
    centre: TileCoord,
    duration: Duration,
    activity: u64,
    seed: u64,
    stats: Arc<BotStats>,
) {
    let Ok(mut stream) = TcpStream::connect(addr).await else {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    };
    let _ = stream.set_nodelay(true);
    stats.connected.fetch_add(1, Ordering::Relaxed);

    // Handshake.
    if send_msg(
        &mut stream,
        &ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "bench".into(),
        }),
    )
    .await
    .is_err()
    {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let mut fb = FrameBuffer::new();
    let mut buf = [0u8; 4096];
    // Read hello reply.
    let hello_ok = loop {
        match tokio::time::timeout(Duration::from_secs(10), stream.read(&mut buf)).await {
            Ok(Ok(0) | Err(_)) | Err(_) => break false,
            Ok(Ok(n)) => {
                fb.push(&buf[..n]);
                match fb.next_frame() {
                    Ok(Some(frame)) => match decode(&frame) {
                        Ok(ServerMessage::HelloReply(HelloReply::Accepted { .. })) => break true,
                        Ok(ServerMessage::HelloReply(_)) => break false,
                        Ok(_) => continue,
                        Err(_) => break false,
                    },
                    Ok(None) => continue,
                    Err(_) => break false,
                }
            }
        }
    };
    if !hello_ok {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    }
    if send_msg(&mut stream, &ClientMessage::Login { name })
        .await
        .is_err()
    {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    }
    // Wait for LoginReply + Welcome.
    let mut welcomed = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while tokio::time::Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_secs(5), stream.read(&mut buf)).await {
            Ok(Ok(0) | Err(_)) | Err(_) => break,
            Ok(Ok(n)) => {
                fb.push(&buf[..n]);
                loop {
                    match fb.next_frame() {
                        Ok(Some(frame)) => match decode(&frame) {
                            Ok(ServerMessage::Welcome { .. }) => {
                                welcomed = true;
                                break;
                            }
                            Ok(ServerMessage::LoginReply(LoginReply::Accepted { .. })) => {}
                            Ok(ServerMessage::LoginReply(_)) => {
                                stats.failed.fetch_add(1, Ordering::Relaxed);
                                return;
                            }
                            Ok(_) => {}
                            Err(_) => {
                                stats.failed.fetch_add(1, Ordering::Relaxed);
                                return;
                            }
                        },
                        Ok(None) => break,
                        Err(_) => {
                            stats.failed.fetch_add(1, Ordering::Relaxed);
                            return;
                        }
                    }
                }
                if welcomed {
                    break;
                }
            }
        }
    }
    if !welcomed {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    }
    stats.welcomed.fetch_add(1, Ordering::Relaxed);

    // Stay connected, drain messages, occasionally walk.
    let mut rng = seed ^ 0xd1ce_5eed;
    let end = tokio::time::Instant::now() + duration;
    while tokio::time::Instant::now() < end {
        // Drain whatever is pending.
        match tokio::time::timeout(Duration::from_millis(100), stream.read(&mut buf)).await {
            Ok(Ok(0) | Err(_)) => {
                stats.disconnected.fetch_add(1, Ordering::Relaxed);
                return;
            }
            Ok(Ok(n)) => {
                fb.push(&buf[..n]);
                // Discard decoded frames; we just want to keep the pipe flowing.
                while let Ok(Some(_)) = fb.next_frame() {}
            }
            Err(_) => {} // timeout, no data
        }
        // Maybe walk.
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        if (rng >> 33) % 100 < activity {
            let dx = ((rng >> 16) % 21) as i32 - 10;
            let dy = ((rng >> 8) % 21) as i32 - 10;
            let msg = ClientMessage::WalkTo {
                x: centre.x + dx,
                y: centre.y + dy,
                run: rng & 1 == 0,
            };
            if send_msg(&mut stream, &msg).await.is_err() {
                stats.disconnected.fetch_add(1, Ordering::Relaxed);
                return;
            }
        }
    }
    // Graceful: just drop the connection.
}

async fn seed_bot_saves(
    db_path: &std::path::Path,
    count: usize,
    centres: &[TileCoord],
    assignment: &[usize],
) -> Result<(), String> {
    let store = SqliteStore::open(db_path)
        .await
        .map_err(|e| format!("open: {e}"))?;
    let (persist, persistence) = Persistence::start_with(store, PersistConfig::default());
    for i in 0..count {
        let name = format!("bench_{i}");
        let pos = centres[assignment[i]];
        let spawn = CharacterSnapshot {
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            implants: Vec::new(),
            known_stops: Some(Vec::new()),
            lost: Vec::new(),
            ignored: Vec::new(),
            vars: Vec::new(),
            skills: Vec::new(),
            pools: Vec::new(),
            cache: None,
            position: pos,
            layout: String::new(),
        };
        let loaded = persist
            .load(name, spawn.clone())
            .await
            .map_err(|e| format!("load {i}: {e}"))?;
        let mut snapshot = loaded.snapshot;
        snapshot.position = pos;
        persist.try_save(SaveRequest {
            character_id: loaded.id,
            snapshot: Some(snapshot),
            ..SaveRequest::default()
        });
    }
    persist.flush().await.map_err(|e| format!("flush: {e}"))?;
    persistence.shutdown().await;
    Ok(())
}

async fn send_msg(stream: &mut TcpStream, msg: &ClientMessage) -> Result<(), ()> {
    let frame = encode_frame(msg).map_err(|_| ())?;
    stream.write_all(&frame).await.map_err(|_| ())
}
