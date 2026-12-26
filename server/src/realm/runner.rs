//! Boots a realm: one gate and, per configured region, either an in-process region bridge+tick
//! (tests, the bench smoke) or a separate `region` child process (`separate_processes`, the
//! `server --realm` path) over loopback TCP. Used by the server CLI (`--realm`), tests and the
//! realm load bench.

use super::{gate, region};
use crate::access::Access;
use crate::persist::{PersistConfig, Persistence, SqliteStore};
use crate::setup::build_world_with;
use crate::tick::{TickBudget, TickHandle, TickRunner};
use shared::coords::TileCoord;
use shared::regions::RegionMap;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener as StdTcpListener};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;

/// How long a spawned region process may take to load its world and report `LISTENING`.
const REGION_START_TIMEOUT: Duration = Duration::from_secs(180);

/// A running region owned by a realm. Exactly one of the in-process pieces or the child/supervisor is set.
pub struct RunningRegion {
    pub id: String,
    pub bridge_addr: SocketAddr,
    tick: Option<TickHandle>,
    bridge: Option<region::RegionBridge>,
    child: Option<Child>,
    /// OS process id when the region runs as its own process; `None` in-process.
    pub child_pid: Option<u32>,
    /// Keeps a separate-process region alive by restarting it at the same address.
    supervisor: Option<RegionSupervisor>,
}

struct RegionSupervisor {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    task: Option<tokio::task::JoinHandle<()>>,
}

/// A running realm (gate + regions). Stops on drop of the handle pieces via explicit `stop`.
pub struct RunningRealm {
    pub gate_addr: SocketAddr,
    pub regions: Vec<RunningRegion>,
    gate: gate::RunningGate,
    _persistence: Persistence,
}

impl RunningRealm {
    pub async fn stop(self) {
        for mut r in self.regions {
            if let Some(tick) = r.tick.take() {
                tick.shutdown();
            }
            if let Some(bridge) = r.bridge.take() {
                bridge.stop().await;
            }
            if let Some(mut sup) = r.supervisor.take() {
                sup.stop.store(true, Ordering::Relaxed);
                if let Some(mut child) = sup.child.lock().unwrap_or_else(|p| p.into_inner()).take()
                {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                if let Some(task) = sup.task.take() {
                    let _ = task.await;
                }
            }
            if let Some(mut child) = r.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        self.gate.stop().await;
    }
}

/// Configuration for starting a local realm.
pub struct RealmConfig {
    pub content: PathBuf,
    pub regions: RegionMap,
    /// Where players arrive (home region spawn).
    pub spawn: TileCoord,
    /// Tick interval per region.
    pub tick: Duration,
    /// World seed.
    pub seed: u64,
    /// Run worlds in online mode.
    pub online: bool,
    /// Dev mode (enables :: commands in worlds).
    pub dev: bool,
    /// SQLite database path; `None` uses an in-memory store.
    pub db_path: Option<PathBuf>,
    /// Gate listen address (default 127.0.0.1:0).
    pub bind: SocketAddr,
    /// Who may sign in and how many at once.
    pub access: Access,
    /// TLS for the public gate listener.
    pub tls: Option<Arc<rustls::ServerConfig>>,
    /// Run each region as its own `region` process instead of an in-process task (stage 5).
    /// The gate and every region share a fresh token for this start (ADR 0043).
    pub separate_processes: bool,
    /// The `region` binary to spawn; `None` looks for one beside the running executable.
    pub region_exe: Option<PathBuf>,
}

/// Start a realm with one region per configured region entry.
/// All regions share one SQLite store owned by the gate.
pub async fn start_realm(cfg: RealmConfig) -> Result<RunningRealm, String> {
    let db_path = cfg
        .db_path
        .clone()
        .unwrap_or_else(|| PathBuf::from(":memory:"));
    let store = SqliteStore::open(&db_path)
        .await
        .map_err(|e| format!("db: {e}"))?;
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let token = cfg.separate_processes.then(realm_token).unwrap_or_default();
    let mut region_addrs = Vec::new();
    let mut regions: Vec<RunningRegion> = Vec::new();
    for def in cfg.regions.regions() {
        let started = start_region(&cfg, def.id.clone(), &token).await;
        let running = match started {
            Ok(running) => running,
            Err(e) => {
                // No realm half-started: take down the regions that did come up.
                for mut r in regions {
                    if let Some(tick) = r.tick.take() {
                        tick.shutdown();
                    }
                    if let Some(mut child) = r.child.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
                return Err(e);
            }
        };
        region_addrs.push((running.id.clone(), running.bridge_addr));
        regions.push(running);
    }

    let home_region = regions
        .first()
        .map(|r| r.id.clone())
        .ok_or_else(|| "no regions configured".to_string())?;
    let gate = gate::start(gate::GateConfig {
        public_addr: cfg.bind,
        region_addrs,
        home_region,
        regions: cfg.regions.clone(),
        access: cfg.access,
        persist,
        spawn: cfg.spawn,
        arrivals: false,
        load_timeout: Duration::from_secs(10),
        fingerprint: 0,
        tls: cfg.tls,
        realm_token: token,
        // Separate-process regions are respawned at the same address by the runner; the gate
        // redials them there. In-process regions have no process to restart.
        reconnect_regions: cfg.separate_processes,
    })
    .await
    .map_err(|e| format!("gate: {e}"))?;

    Ok(RunningRealm {
        gate_addr: gate.addr,
        regions,
        gate,
        _persistence,
    })
}

/// Start one region: a child `region` process (which builds its world, listens and ticks over
/// there), or the in-process bridge+tick in this process.
async fn start_region(
    cfg: &RealmConfig,
    region_id: String,
    token: &str,
) -> Result<RunningRegion, String> {
    if cfg.separate_processes {
        let exe = cfg.region_exe.clone().unwrap_or_else(default_region_exe);
        let (addr, supervisor, child_pid) =
            spawn_supervised_region(&exe, cfg, region_id.clone(), token.to_owned())?;
        return Ok(RunningRegion {
            id: region_id,
            bridge_addr: addr,
            tick: None,
            bridge: None,
            child: None,
            child_pid: Some(child_pid),
            supervisor: Some(supervisor),
        });
    }

    let (events_tx, events_rx) = mpsc::channel(256);
    let mut world = build_world_with(&cfg.content, cfg.seed, cfg.dev, cfg.online)
        .map_err(|e| format!("world {region_id}: {e}"))?;
    world.set_region(region_id.clone(), cfg.regions.clone());
    let bind: SocketAddr = "127.0.0.1:0"
        .parse()
        .expect("loopback socket address is valid");
    let (bridge, region_persist, handover_tx) =
        region::listen_named(bind, region_id.clone(), events_tx)
            .await
            .map_err(|e| format!("bridge {region_id}: {e}"))?;
    world.set_handover_tx(handover_tx);
    let tick = TickRunner::spawn_full(
        world,
        events_rx,
        cfg.tick,
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );
    Ok(RunningRegion {
        id: region_id.clone(),
        bridge_addr: bridge.addr,
        tick: Some(tick),
        bridge: Some(bridge),
        child: None,
        child_pid: None,
        supervisor: None,
    })
}

/// Pick a loopback port for a region to bind. The probe listener is dropped before the child
/// starts, so there is a small race; the supervisor retries the whole spawn if the child fails.
fn reserve_loopback_port() -> Result<u16, String> {
    let listener = StdTcpListener::bind("127.0.0.1:0").map_err(|e| format!("reserve port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("reserve port: {e}"))?
        .port();
    drop(listener);
    Ok(port)
}

/// Spawn a region child process and keep it alive at the same address. The first start must
/// succeed (and report `LISTENING`) before this returns; later crashes are restarted with backoff
/// on the same port so the gate can redial it (ADR 0043).
fn spawn_supervised_region(
    exe: &std::path::Path,
    cfg: &RealmConfig,
    region_id: String,
    token: String,
) -> Result<(SocketAddr, RegionSupervisor, u32), String> {
    let port = reserve_loopback_port()?;
    let addr: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|e| format!("region {region_id}: bad port: {e}"))?;
    let spawn_cfg = RegionSpawnCfg::from(cfg);
    let child = spawn_region_process(exe, &region_id, &spawn_cfg, &token, addr)?;
    let pid = child.id();
    let shared = Arc::new(Mutex::new(Some(child)));
    let shared_child = shared.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = stop.clone();
    let exe = exe.to_path_buf();
    let cfg = RegionSpawnCfg::from(cfg);
    let task = tokio::spawn(async move {
        let mut backoff = Duration::from_millis(250);
        loop {
            tokio::time::sleep(Duration::from_millis(200)).await;
            if stop_flag.load(Ordering::Relaxed) {
                break;
            }
            let exited = {
                let mut guard = shared_child.lock().unwrap_or_else(|p| p.into_inner());
                match guard.as_mut() {
                    Some(child) => match child.try_wait() {
                        Ok(Some(status)) => Some(Ok(status)),
                        Ok(None) => continue,
                        Err(e) => Some(Err(e)),
                    },
                    None => None,
                }
            };
            let Some(status) = exited else {
                break;
            };
            if stop_flag.load(Ordering::Relaxed) {
                break;
            }
            match status {
                Ok(status) => {
                    tracing::warn!(region = %region_id, %status, "region process exited; restarting");
                }
                Err(e) => {
                    tracing::warn!(region = %region_id, error = %e, "region process wait failed; restarting");
                }
            }
            // Drop the dead handle before waiting to restart.
            {
                let mut guard = shared_child.lock().unwrap_or_else(|p| p.into_inner());
                let _ = guard.take();
            }
            tokio::time::sleep(backoff).await;
            if stop_flag.load(Ordering::Relaxed) {
                break;
            }
            match spawn_region_process(&exe, &region_id, &cfg, &token, addr) {
                Ok(new_child) => {
                    tracing::info!(region = %region_id, pid = new_child.id(), "region process restarted");
                    let mut guard = shared_child.lock().unwrap_or_else(|p| p.into_inner());
                    if stop_flag.load(Ordering::Relaxed) {
                        let mut child = new_child;
                        let _ = child.kill();
                        let _ = child.wait();
                    } else {
                        *guard = Some(new_child);
                    }
                    backoff = Duration::from_millis(250);
                }
                Err(e) => {
                    tracing::warn!(region = %region_id, error = %e, "region restart failed; retrying");
                    backoff = (backoff * 2).min(Duration::from_secs(5));
                }
            }
        }
    });
    Ok((
        addr,
        RegionSupervisor {
            stop,
            child: shared,
            task: Some(task),
        },
        pid,
    ))
}

#[derive(Clone)]
struct RegionSpawnCfg {
    content: PathBuf,
    seed: u64,
    tick: Duration,
    dev: bool,
    online: bool,
}

impl From<&RealmConfig> for RegionSpawnCfg {
    fn from(cfg: &RealmConfig) -> Self {
        Self {
            content: cfg.content.clone(),
            seed: cfg.seed,
            tick: cfg.tick,
            dev: cfg.dev,
            online: cfg.online,
        }
    }
}

/// Spawn one `region` binary, wait for its `LISTENING <addr>` line, and hand back the child.
/// The child's stdout keeps draining on a thread so its pipe can never fill; its log goes to
/// stderr, inherited. `bind` is the address the child must listen on (fixed for restarts).
fn spawn_region_process(
    exe: &std::path::Path,
    region_id: &str,
    cfg: &RegionSpawnCfg,
    token: &str,
    bind: SocketAddr,
) -> Result<Child, String> {
    if !exe.is_file() {
        return Err(format!(
            "region {region_id}: region binary not found at {} \
             (build it with `cargo build -p server --bin region` beside the server binary, \
             or pass region_exe)",
            exe.display()
        ));
    }
    let mut cmd = Command::new(exe);
    cmd.args([
        "--region",
        region_id,
        "--content",
        &cfg.content.to_string_lossy(),
        "--bind",
        &bind.to_string(),
        "--seed",
        &cfg.seed.to_string(),
        "--tick-ms",
        &cfg.tick.as_millis().to_string(),
    ])
    .env("LAST_NEON_REALM_TOKEN", token)
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::inherit());
    if cfg.dev {
        cmd.arg("--dev");
    }
    if cfg.online {
        cmd.arg("--online");
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("region {region_id}: cannot start {}: {e}", exe.display()))?;
    let pid = child.id();
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("region {region_id}: no stdout pipe"))?;
    // First line back over a channel (with a timeout); the thread then drains the pipe to EOF.
    let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
    std::thread::spawn(move || {
        let mut lines = BufReader::new(stdout).lines();
        let _ = tx.send(lines.next().and_then(Result::ok));
        for line in lines.by_ref() {
            if line.is_err() {
                break;
            }
        }
    });
    let fail = |child: &mut Child, why: String| -> String {
        let _ = child.kill();
        let _ = child.wait();
        why
    };
    let line = match rx.recv_timeout(REGION_START_TIMEOUT) {
        Ok(Some(line)) => line,
        Ok(None) => {
            return Err(fail(
                &mut child,
                format!("region {region_id}: process {pid} exited before listening"),
            ));
        }
        Err(_) => {
            return Err(fail(
                &mut child,
                format!(
                    "region {region_id}: process {pid} did not listen within {}s",
                    REGION_START_TIMEOUT.as_secs()
                ),
            ));
        }
    };
    let reported: SocketAddr = line
        .strip_prefix("LISTENING ")
        .and_then(|s| s.trim().parse().ok())
        .ok_or_else(|| {
            fail(
                &mut child,
                format!("region {region_id}: unexpected first line {line:?}"),
            )
        })?;
    if !reported.ip().is_loopback() {
        return Err(fail(
            &mut child,
            format!("region {region_id}: bound non-loopback {reported}; refusing"),
        ));
    }
    if reported != bind {
        return Err(fail(
            &mut child,
            format!("region {region_id}: listened on {reported}, expected {bind}"),
        ));
    }
    Ok(child)
}

/// The `region` binary beside this executable (`region` on Unix, `region.exe` on Windows).
pub fn default_region_exe() -> PathBuf {
    let name = if cfg!(windows) {
        "region.exe"
    } else {
        "region"
    };
    std::env::current_exe()
        .unwrap_or_else(|_| PathBuf::from(name))
        .with_file_name(name)
}

/// A fresh token for one realm start: time and pid mixed together (splitmix64 rounds).
/// It guards the loopback channel against other local processes for this start's lifetime;
/// it is not a credential for anything beyond that.
fn realm_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
        .unwrap_or(0);
    let round = |mut x: u64| {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    };
    let a = round(nanos ^ (u64::from(std::process::id()) << 32));
    let b = round(a ^ nanos.rotate_left(23));
    format!("{a:016x}{b:016x}")
}
