//! Boots a realm: one gate and one region process (in-process over loopback TCP) per configured region.
//! Used by the server CLI (`--realm`), tests and the realm load bench.

use super::{gate, region};
use crate::access::Access;
use crate::persist::{PersistConfig, Persistence, SqliteStore};
use crate::setup::build_world_with;
use crate::tick::{TickBudget, TickHandle, TickRunner};
use shared::coords::TileCoord;
use shared::regions::RegionMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

/// A running region owned by a realm.
pub struct RunningRegion {
    pub id: String,
    pub bridge_addr: SocketAddr,
    pub tick: TickHandle,
    _bridge: region::RegionBridge,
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
        for r in self.regions {
            r.tick.shutdown();
            r._bridge.stop().await;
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
}

/// Start a realm with one in-process region per configured region entry.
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

    let mut region_addrs = Vec::new();
    let mut regions = Vec::new();
    for def in cfg.regions.regions() {
        let (events_tx, events_rx) = mpsc::channel(256);
        let mut world = build_world_with(&cfg.content, cfg.seed, cfg.dev, cfg.online)
            .map_err(|e| format!("world {}: {e}", def.id))?;
        world.set_region(def.id.clone(), cfg.regions.clone());
        let bind: SocketAddr = "127.0.0.1:0"
            .parse()
            .expect("loopback socket address is valid");
        let (bridge, region_persist, handover_tx) =
            region::listen_named(bind, def.id.clone(), events_tx)
                .await
                .map_err(|e| format!("bridge {}: {e}", def.id))?;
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
        region_addrs.push((def.id.clone(), bridge.addr));
        regions.push(RunningRegion {
            id: def.id.clone(),
            bridge_addr: bridge.addr,
            tick,
            _bridge: bridge,
        });
    }

    let home_region = regions
        .first()
        .map(|r| r.id.clone())
        .ok_or_else(|| "no regions configured".to_string())?;
    let gate = gate::start(gate::GateConfig {
        public_addr: cfg.bind,
        region_addrs,
        home_region,
        access: cfg.access,
        persist,
        spawn: cfg.spawn,
        arrivals: false,
        load_timeout: Duration::from_secs(10),
        fingerprint: 0,
        tls: cfg.tls,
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
