//! One region of a realm, as its own process (online stage 5, ADR 0043).
//! Usage: `region --region <id> [--bind <ip:port>] [--content <dir>] [--seed <n>] [--tick-ms <n>] [--dev] [--online]`
//! The shared realm token comes from the `LAST_NEON_REALM_TOKEN` environment variable. The first
//! stdout line once listening is `LISTENING <addr>` (the parent reads it); the log goes to stderr.
//! Saves are forwarded to the gate over the internal channel; this process never opens the database.
#![forbid(unsafe_code)]

use server::realm::region;
use server::tick::{TickBudget, TickRunner};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing_subscriber::EnvFilter;

fn usage() -> ! {
    eprintln!(
        "usage: region --region <id> [--bind <ip:port>] [--content <dir>] [--seed <n>] [--tick-ms <n>] [--dev] [--online]"
    );
    std::process::exit(2);
}

fn main() {
    let mut region_id: Option<String> = None;
    let mut bind: SocketAddr = "127.0.0.1:0".parse().expect("loopback address is valid");
    let mut content = PathBuf::from("content");
    let mut seed: u64 = 1;
    let mut tick_ms: u64 = 100;
    let (mut dev, mut online) = (false, false);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--region" => region_id = args.next(),
            "--bind" => {
                bind = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| usage());
            }
            "--content" => content = PathBuf::from(args.next().unwrap_or_else(|| usage())),
            "--seed" => {
                seed = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| usage());
            }
            "--tick-ms" => {
                tick_ms = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| usage());
            }
            "--dev" => dev = true,
            "--online" => online = true,
            _ => usage(),
        }
    }
    let Some(region_id) = region_id else { usage() };

    // Logs go to stderr: stdout carries only the `LISTENING` line the parent reads.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let token = std::env::var("LAST_NEON_REALM_TOKEN")
        .ok()
        .filter(|t| !t.is_empty());
    if !bind.ip().is_loopback() && token.is_none() {
        tracing::error!(%bind, "a non-loopback region bind needs LAST_NEON_REALM_TOKEN");
        std::process::exit(1);
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| {
            tracing::error!("cannot start tokio runtime: {e}");
            std::process::exit(1);
        });
    rt.block_on(run(RegionArgs {
        region_id,
        bind,
        content,
        seed,
        tick: Duration::from_millis(tick_ms),
        dev,
        online,
        token,
    }));
}

struct RegionArgs {
    region_id: String,
    bind: SocketAddr,
    content: PathBuf,
    seed: u64,
    tick: Duration,
    dev: bool,
    online: bool,
    token: Option<String>,
}

async fn run(args: RegionArgs) {
    let regions = shared::regions::load(&args.content).unwrap_or_else(|e| {
        tracing::error!("{e}");
        std::process::exit(1);
    });
    if regions.get(&args.region_id).is_none() {
        tracing::error!(
            region = %args.region_id,
            "no such region in content/regions.toml ({} known)",
            regions.regions().len()
        );
        std::process::exit(1);
    }
    let mut world =
        server::setup::build_world_with(&args.content, args.seed, args.dev, args.online)
            .unwrap_or_else(|e| {
                tracing::error!(region = %args.region_id, "world: {e}");
                std::process::exit(1);
            });
    world.set_region(args.region_id.clone(), regions);
    let (events_tx, events_rx) = mpsc::channel(256);
    let (mut bridge, region_persist, handover_tx) =
        region::listen_named_token(args.bind, args.region_id.clone(), events_tx, args.token)
            .await
            .unwrap_or_else(|e| {
                tracing::error!(region = %args.region_id, "bridge: {e}");
                std::process::exit(1);
            });
    world.set_handover_tx(handover_tx);
    let tick = TickRunner::spawn_full(
        world,
        events_rx,
        args.tick,
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );
    tracing::info!(region = %args.region_id, addr = %bridge.addr, "region listening for its gate");
    println!("LISTENING {}", bridge.addr);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();

    tokio::select! {
        result = tokio::signal::ctrl_c() => {
            if let Err(e) = result {
                tracing::error!(error = %e, "cannot listen for ctrl-c; running until killed");
                std::future::pending::<()>().await;
            }
            tracing::info!(region = %args.region_id, "told to stop");
        }
        () = told_to_stop() => tracing::info!(region = %args.region_id, "told to stop"),
        // The gate went away (stopped, crashed, killed): a region without its gate only ticks
        // for nobody, so it leaves with it instead of running orphaned.
        () = bridge.wait() => {
            tracing::warn!(region = %args.region_id, "gate connection lost; region exiting");
        }
    }
    tick.shutdown();
    bridge.stop().await;
}

/// Resolves when the system asks the process to end (`systemctl stop`, `docker stop`, a plain `kill`).
#[cfg(unix)]
async fn told_to_stop() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut asked) => {
            asked.recv().await;
        }
        Err(e) => {
            tracing::error!(error = %e, "cannot listen for SIGTERM; ctrl-c still stops cleanly");
            std::future::pending::<()>().await;
        }
    }
}

/// Windows has no such signal.
#[cfg(not(unix))]
async fn told_to_stop() {
    std::future::pending::<()>().await;
}
