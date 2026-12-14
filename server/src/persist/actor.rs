//! The persistence actor: the only task that touches the database, fed by an ordered command queue.
//!
//! * The tick thread never waits for database IO in the normal case. If the bounded snapshot or audit backlog fills,
//!   it waits for committed writes to free capacity. This pauses world ticks rather than dropping state or audit
//!   records, and bounds actor memory during a database outage. Repeated queued saves coalesce to the newest snapshot;
//!   every audit line is retained. Shutdown wakes blocked submissions so the final tick can finish before draining.
//! * Ordering: before the actor handles *any* command it writes every pending save. A load queued after a save
//!   therefore always sees it (logout then immediate login returns the fresh position).
//! * A failing database is retried every `retry_interval` while the actor is running. Shutdown makes the configured
//!   final attempts and logs any saves or audit entries still unwritten. A load that would return a character with
//!   an unwritten save is refused instead of returning stale data.

use super::snapshot::{CharacterSnapshot, SnapshotError};
use super::{AccountRepo, AuditEntry, CharacterRepo, LoadedCharacter, StoreError};
use shared::names::canonical_key;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tracing::{error, warn};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveRequest {
    pub character_id: i64,
    pub snapshot: CharacterSnapshot,
    /// Item movements this save accounts for.
    pub audit: Vec<AuditEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PersistError {
    /// The stored character is unreadable; it was not touched and no new character was created.
    #[error("stored character is unreadable: {0}")]
    Unreadable(SnapshotError),
    /// The persistence actor has stopped.
    #[error("persistence is not running")]
    Unavailable,
    #[error("database error: {0}")]
    Store(String),
}

#[derive(Clone, Copy, Debug)]
pub struct PersistConfig {
    /// Command queue capacity (loads, flushes and wake-ups; saves do not queue here).
    pub queue: usize,
    /// How long to wait before retrying after a failed write.
    pub retry_interval: Duration,
    /// Attempts made to write remaining saves and audit entries during shutdown before giving up (logged).
    pub shutdown_attempts: u32,
    /// Maximum queued or in-flight character snapshots before the tick thread applies backpressure.
    pub max_pending_saves: usize,
    /// Maximum queued or in-flight audit entries before the tick thread applies backpressure.
    pub max_pending_audit_entries: usize,
}

impl Default for PersistConfig {
    fn default() -> Self {
        Self {
            queue: 256,
            retry_interval: Duration::from_millis(500),
            shutdown_attempts: 5,
            max_pending_saves: 4_096,
            max_pending_audit_entries: 16_384,
        }
    }
}

enum Command {
    Wake,
    Flush(oneshot::Sender<Result<(), PersistError>>),
    Load {
        name: String,
        spawn: Box<CharacterSnapshot>,
        reply: oneshot::Sender<Result<LoadedCharacter, PersistError>>,
    },
    Shutdown,
}

/// Not yet written: the newest snapshot of each character with every log line since the last write.
#[derive(Default)]
struct Queued {
    saves: BTreeMap<i64, (CharacterSnapshot, Vec<AuditEntry>)>,
    log: Vec<AuditEntry>,
    /// Includes saves and audit lines currently being written by the actor.
    save_entries: usize,
    audit_entries: usize,
    /// Once draining starts, submissions may finish without waiting for capacity.
    draining: bool,
    closed: bool,
}

struct Pending {
    queued: Mutex<Queued>,
    capacity_changed: Condvar,
    max_saves: usize,
    max_audit_entries: usize,
}

impl Queued {
    fn is_empty(&self) -> bool {
        self.saves.is_empty() && self.log.is_empty()
    }
}

impl Pending {
    fn new(max_saves: usize, max_audit_entries: usize) -> Self {
        Self {
            queued: Mutex::new(Queued::default()),
            capacity_changed: Condvar::new(),
            max_saves: max_saves.max(1),
            max_audit_entries: max_audit_entries.max(1),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Queued> {
        self.queued.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Reserve capacity before taking ownership of a save or audit batch. An indivisible audit batch may exceed
    /// the configured budget when it is the only outstanding batch; later submissions wait for a committed write.
    /// Repeated saves for a character already in the map coalesce without consuming another save slot.
    fn reserve(
        &self,
        character_id: Option<i64>,
        audit_count: usize,
    ) -> Option<std::sync::MutexGuard<'_, Queued>> {
        let mut queued = self.lock();
        loop {
            if queued.closed {
                return None;
            }
            let needs_save_slot = character_id.is_some_and(|id| !queued.saves.contains_key(&id));
            let saves_full = needs_save_slot && queued.save_entries >= self.max_saves;
            let audit_full = audit_count > 0
                && queued.audit_entries > 0
                && queued.audit_entries.saturating_add(audit_count) > self.max_audit_entries;
            if queued.draining || (!saves_full && !audit_full) {
                if needs_save_slot {
                    queued.save_entries = queued.save_entries.saturating_add(1);
                }
                queued.audit_entries = queued.audit_entries.saturating_add(audit_count);
                return Some(queued);
            }
            queued = self
                .capacity_changed
                .wait(queued)
                .unwrap_or_else(|p| p.into_inner());
        }
    }

    fn release_save(&self) {
        let mut queued = self.lock();
        debug_assert!(queued.save_entries > 0);
        queued.save_entries = queued.save_entries.saturating_sub(1);
        self.capacity_changed.notify_all();
    }

    fn release_audit(&self, count: usize) {
        if count == 0 {
            return;
        }
        let mut queued = self.lock();
        debug_assert!(queued.audit_entries >= count);
        queued.audit_entries = queued.audit_entries.saturating_sub(count);
        self.capacity_changed.notify_all();
    }

    /// Called before stopping the tick thread. Wakes producers blocked by a full queue so the current tick finishes.
    fn begin_draining(&self) {
        self.lock().draining = true;
        self.capacity_changed.notify_all();
    }

    fn close(&self) {
        let mut queued = self.lock();
        queued.draining = true;
        queued.closed = true;
        self.capacity_changed.notify_all();
    }
}

/// Cheap to clone; shared by the tick thread and the connection tasks.
#[derive(Clone)]
pub struct PersistHandle {
    tx: mpsc::Sender<Command>,
    pending: Arc<Pending>,
}

/// Owns the actor task. Keep it until shutdown.
pub struct Persistence {
    tx: mpsc::Sender<Command>,
    task: JoinHandle<()>,
}

impl Persistence {
    /// Spawn the actor on the current tokio runtime.
    pub fn start<S>(store: S) -> (PersistHandle, Persistence)
    where
        S: AccountRepo + CharacterRepo + Send + Sync + 'static,
    {
        Self::start_with(store, PersistConfig::default())
    }

    pub fn start_with<S>(store: S, cfg: PersistConfig) -> (PersistHandle, Persistence)
    where
        S: AccountRepo + CharacterRepo + Send + Sync + 'static,
    {
        let (tx, rx) = mpsc::channel(cfg.queue.max(1));
        let pending = Arc::new(Pending::new(
            cfg.max_pending_saves,
            cfg.max_pending_audit_entries,
        ));
        let task = tokio::spawn(run(store, pending.clone(), rx, cfg));
        (
            PersistHandle {
                tx: tx.clone(),
                pending: pending.clone(),
            },
            Persistence { tx, task },
        )
    }

    /// Drain pending writes, answer queued commands, then stop. The caller must stop producers first; the tick
    /// handle opens the drain and joins the tick thread before this method is called. Exhausted retries are logged.
    pub async fn shutdown(self) {
        let _ = self.tx.send(Command::Shutdown).await;
        let _ = self.task.await;
    }
}

impl PersistHandle {
    /// Log in: find or create the account and character for `name` (already validated), returning the saved state,
    /// or `spawn` for a new character. Sees every `submit_save` made before this call.
    pub async fn load(
        &self,
        name: String,
        spawn: CharacterSnapshot,
    ) -> Result<LoadedCharacter, PersistError> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Load {
                name,
                spawn: Box::new(spawn),
                reply,
            })
            .await
            .map_err(|_| PersistError::Unavailable)?;
        rx.await.map_err(|_| PersistError::Unavailable)?
    }

    /// Queue a save. A newer snapshot replaces an unwritten older one, while every audit line is retained. The
    /// calling tick thread waits if either bounded backlog is full; shutdown releases that wait for the final tick.
    pub fn submit_save(&self, req: SaveRequest) {
        let character_id = req.character_id;
        let Some(mut queued) = self.pending.reserve(Some(character_id), req.audit.len()) else {
            warn!(
                character_id,
                "save queued after the persistence actor stopped"
            );
            return;
        };
        let entry = queued
            .saves
            .entry(character_id)
            .or_insert_with(|| (req.snapshot.clone(), Vec::new()));
        entry.0 = req.snapshot;
        entry.1.extend(req.audit);
        drop(queued);
        self.wake();
    }

    /// Queue log lines that belong to no save. The calling tick thread waits for durable writes when the
    /// configured audit backlog is full; entries are never dropped to make room.
    pub fn submit_audit(&self, audit: Vec<AuditEntry>) {
        if !audit.is_empty() {
            let Some(mut queued) = self.pending.reserve(None, audit.len()) else {
                warn!("item log queued after the persistence actor stopped");
                return;
            };
            queued.log.extend(audit);
            drop(queued);
            self.wake();
        }
    }

    /// Let pending submissions finish while the tick thread exits. The actor is shut down only after it joins.
    pub(crate) fn begin_draining(&self) {
        self.pending.begin_draining();
    }

    fn wake(&self) {
        // If the queue is full the actor has plenty to do and will write pending saves before each command.
        match self.tx.try_send(Command::Wake) {
            Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => {}
            Err(mpsc::error::TrySendError::Closed(_)) => {
                warn!("save queued after the persistence actor stopped");
            }
        }
    }

    /// Wait until every save made so far has been written. `Err` if the database is failing.
    pub async fn flush(&self) -> Result<(), PersistError> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(Command::Flush(reply))
            .await
            .map_err(|_| PersistError::Unavailable)?;
        rx.await.map_err(|_| PersistError::Unavailable)?
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

struct Actor<S> {
    store: S,
    pending: Arc<Pending>,
    retry_interval: Duration,
    /// After a failed write, opportunistic writes (wake-ups) wait until this instant.
    backoff_until: Option<Instant>,
}

impl<S: AccountRepo + CharacterRepo> Actor<S> {
    /// Write all pending saves. Returns whether everything was written. `force` ignores the retry backoff.
    async fn write_pending(&mut self, force: bool) -> bool {
        if !force && self.backoff_until.is_some_and(|t| Instant::now() < t) {
            return self.pending.lock().is_empty();
        }
        let log = std::mem::take(&mut self.pending.lock().log);
        if !log.is_empty() {
            if let Err(e) = self.store.record(&log, unix_now()).await {
                error!(error = %e, "writing the item log failed; will retry");
                self.pending.lock().log.splice(0..0, log);
                self.backoff_until = Some(Instant::now() + self.retry_interval);
                return false;
            }
            self.pending.release_audit(log.len());
        }
        loop {
            let next = self.pending.lock().saves.pop_first();
            let Some((id, (snapshot, audit))) = next else {
                self.backoff_until = None;
                return true;
            };
            if let Err(e) = self.store.save(id, &snapshot, &audit, unix_now()).await {
                error!(character_id = id, error = %e, "saving character failed; will retry");
                // Put it back, keeping a newer snapshot if one arrived meanwhile, with the older lines first.
                let mut queued = self.pending.lock();
                let already_queued = queued.saves.contains_key(&id);
                let entry = queued
                    .saves
                    .entry(id)
                    .or_insert_with(|| (snapshot, Vec::new()));
                entry.1.splice(0..0, audit);
                if already_queued {
                    // The newer queued snapshot absorbed this in-flight save, so two slots became one.
                    debug_assert!(queued.save_entries > 0);
                    queued.save_entries = queued.save_entries.saturating_sub(1);
                    self.pending.capacity_changed.notify_all();
                }
                self.backoff_until = Some(Instant::now() + self.retry_interval);
                return false;
            }
            self.pending.release_audit(audit.len());
            self.pending.release_save();
        }
    }

    async fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Wake => {
                self.write_pending(false).await;
            }
            Command::Flush(reply) => {
                let ok = self.write_pending(true).await;
                let _ = reply.send(if ok {
                    Ok(())
                } else {
                    Err(PersistError::Store("saves are failing".into()))
                });
            }
            Command::Load { name, spawn, reply } => {
                self.write_pending(true).await;
                let result = self.load(&name, *spawn).await;
                let _ = reply.send(result);
            }
            Command::Shutdown => {}
        }
    }

    async fn load(
        &mut self,
        name: &str,
        spawn: CharacterSnapshot,
    ) -> Result<LoadedCharacter, PersistError> {
        let key = canonical_key(name);
        let now = unix_now();
        let account = self
            .store
            .find_or_create(name, &key, now)
            .await
            .map_err(to_persist_error)?;
        let loaded = self
            .store
            .load_or_create(&account, name, &key, now, spawn)
            .await
            .map_err(to_persist_error)?;
        if self.pending.lock().saves.contains_key(&loaded.id) {
            // The database is failing and holds an older copy than the one we accepted: do not hand out stale state.
            return Err(PersistError::Store(
                "character has unsaved changes that could not be written".into(),
            ));
        }
        Ok(loaded)
    }
}

fn to_persist_error(e: StoreError) -> PersistError {
    match e {
        StoreError::Unreadable { reason, .. } => PersistError::Unreadable(reason),
        other => PersistError::Store(other.to_string()),
    }
}

async fn drain_pending<S: AccountRepo + CharacterRepo>(
    actor: &mut Actor<S>,
    shutdown_attempts: u32,
    retry_interval: Duration,
) {
    let mut attempts = 0;
    while !actor.write_pending(true).await {
        attempts += 1;
        if attempts >= shutdown_attempts.max(1) {
            let (lost, lost_audit) = {
                let queued = actor.pending.lock();
                (queued.save_entries, queued.audit_entries)
            };
            error!(
                lost,
                lost_audit, "shutting down with unsaved persistence data"
            );
            break;
        }
        tokio::time::sleep(retry_interval).await;
    }
    actor.pending.close();
}

async fn run<S>(
    store: S,
    pending: Arc<Pending>,
    mut rx: mpsc::Receiver<Command>,
    cfg: PersistConfig,
) where
    S: AccountRepo + CharacterRepo + Send + Sync + 'static,
{
    let mut actor = Actor {
        store,
        pending,
        retry_interval: cfg.retry_interval,
        backoff_until: None,
    };
    loop {
        let have_pending = !actor.pending.lock().is_empty();
        let cmd = if have_pending {
            match tokio::time::timeout(cfg.retry_interval, rx.recv()).await {
                Ok(cmd) => cmd,
                Err(_) => Some(Command::Wake),
            }
        } else {
            rx.recv().await
        };
        match cmd {
            None => break, // every handle is gone
            Some(Command::Shutdown) => {
                rx.close();
                while let Ok(cmd) = rx.try_recv() {
                    actor.handle(cmd).await;
                }
                drain_pending(&mut actor, cfg.shutdown_attempts, cfg.retry_interval).await;
                return;
            }
            Some(cmd) => actor.handle(cmd).await,
        }
    }
    drain_pending(&mut actor, cfg.shutdown_attempts, cfg.retry_interval).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::SqliteStore;
    use shared::coords::TileCoord;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    fn at(x: i32) -> CharacterSnapshot {
        CharacterSnapshot {
            position: TileCoord::new(x, 32, 0),
            run_energy: shared::constants::RUN_ENERGY_MAX,
            layout: String::new(),
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            implants: Vec::new(),
            charge: shared::implant::CHARGE_MAX,
            known_stops: Some(Vec::new()),
            vars: Vec::new(),
            skills: Vec::new(),
            health: None,
            cache: None,
        }
    }

    /// A real in-memory store with switches for blocking and failing writes, and a write counter.
    #[derive(Clone)]
    struct Flaky {
        inner: SqliteStore,
        blocked: Arc<AtomicBool>,
        failing: Arc<AtomicBool>,
        writes: Arc<AtomicUsize>,
        record_attempts: Arc<AtomicUsize>,
        save_attempts: Arc<AtomicUsize>,
    }

    impl Flaky {
        async fn new() -> Self {
            Self {
                inner: SqliteStore::open(Path::new(":memory:")).await.unwrap(),
                blocked: Arc::default(),
                failing: Arc::default(),
                writes: Arc::default(),
                record_attempts: Arc::default(),
                save_attempts: Arc::default(),
            }
        }
    }

    impl AccountRepo for Flaky {
        async fn find_or_create(
            &self,
            username: &str,
            key: &str,
            now: i64,
        ) -> Result<super::super::Account, StoreError> {
            self.inner.find_or_create(username, key, now).await
        }
    }

    impl CharacterRepo for Flaky {
        async fn record(&self, audit: &[AuditEntry], now: i64) -> Result<(), StoreError> {
            self.record_attempts.fetch_add(1, Ordering::SeqCst);
            while self.blocked.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            if self.failing.load(Ordering::SeqCst) {
                return Err(StoreError::NoSuchCharacter(-1));
            }
            self.inner.record(audit, now).await
        }

        async fn load_or_create(
            &self,
            account: &super::super::Account,
            name: &str,
            key: &str,
            now: i64,
            spawn: CharacterSnapshot,
        ) -> Result<LoadedCharacter, StoreError> {
            self.inner
                .load_or_create(account, name, key, now, spawn)
                .await
        }

        async fn save(
            &self,
            id: i64,
            snapshot: &CharacterSnapshot,
            audit: &[AuditEntry],
            now: i64,
        ) -> Result<(), StoreError> {
            self.save_attempts.fetch_add(1, Ordering::SeqCst);
            while self.blocked.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            if self.failing.load(Ordering::SeqCst) {
                return Err(StoreError::NoSuchCharacter(-1));
            }
            self.writes.fetch_add(1, Ordering::SeqCst);
            self.inner.save(id, snapshot, audit, now).await
        }
    }

    fn audit_for(character_id: Option<i64>, item: u32) -> AuditEntry {
        AuditEntry {
            tick: 1,
            character_id,
            item,
            count: 1,
            reason: "test",
        }
    }

    fn audit(item: u32) -> AuditEntry {
        audit_for(None, item)
    }

    fn fast() -> PersistConfig {
        PersistConfig {
            retry_interval: Duration::from_millis(10),
            shutdown_attempts: 3,
            ..PersistConfig::default()
        }
    }

    async fn stored_x(store: &Flaky, id: i64) -> i32 {
        let (data, _): (String, i64) =
            sqlx::query_as("SELECT data, id FROM characters WHERE id = ?")
                .bind(id)
                .fetch_one(store.inner.pool())
                .await
                .unwrap();
        CharacterSnapshot::from_stored(1, &data).unwrap().position.x
    }

    #[tokio::test]
    async fn save_then_load_returns_the_saved_snapshot() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store, fast());
        let c = h.load("Bob".into(), at(32)).await.unwrap();
        assert!(c.is_new);
        h.submit_save(SaveRequest {
            audit: Vec::new(),
            character_id: c.id,
            snapshot: at(50),
        });
        let again = h.load("bob".into(), at(32)).await.unwrap();
        assert_eq!((again.is_new, again.snapshot), (false, at(50)));
        p.shutdown().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn interleaved_saves_and_loads_never_see_stale_positions() {
        let (h, p) = Persistence::start_with(Flaky::new().await, fast());
        let mut tasks = Vec::new();
        for t in 0..8 {
            let h = h.clone();
            tasks.push(tokio::spawn(async move {
                let c = h.load(format!("Player {t}x"), at(0)).await.unwrap();
                for k in 1..=100 {
                    h.submit_save(SaveRequest {
                        audit: Vec::new(),
                        character_id: c.id,
                        snapshot: at(k),
                    });
                    let seen = h.load(format!("player_{t}x"), at(0)).await.unwrap();
                    assert_eq!(seen.snapshot, at(k), "task {t} iteration {k}");
                }
            }));
        }
        for t in tasks {
            t.await.unwrap();
        }
        p.shutdown().await;
    }

    #[tokio::test]
    async fn shutdown_writes_every_queued_save() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let mut ids = Vec::new();
        for i in 0..50 {
            ids.push(h.load(format!("Char {i:02}"), at(0)).await.unwrap().id);
        }
        store.blocked.store(true, Ordering::SeqCst);
        for (i, id) in ids.iter().enumerate() {
            h.submit_save(SaveRequest {
                audit: Vec::new(),
                character_id: *id,
                snapshot: at(100 + i as i32),
            });
        }
        store.blocked.store(false, Ordering::SeqCst);
        p.shutdown().await;
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(stored_x(&store, *id).await, 100 + i as i32);
        }
    }

    #[tokio::test]
    async fn saves_for_a_blocked_store_coalesce_to_the_newest() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);
        for i in 1..=10_000 {
            h.submit_save(SaveRequest {
                audit: Vec::new(),
                character_id: id,
                snapshot: at(i),
            });
        }
        assert!(h.pending.lock().saves.len() <= 1, "bounded memory");
        store.blocked.store(false, Ordering::SeqCst);
        h.flush().await.unwrap();
        assert!(
            store.writes.load(Ordering::SeqCst) <= 2,
            "writes: {}",
            store.writes.load(Ordering::SeqCst)
        );
        assert_eq!(stored_x(&store, id).await, 10_000);
        p.shutdown().await;
    }

    #[tokio::test]
    async fn distinct_character_saves_apply_backpressure_at_the_snapshot_limit() {
        let store = Flaky::new().await;
        let cfg = PersistConfig {
            max_pending_saves: 1,
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let first = h.load("First".into(), at(0)).await.unwrap().id;
        let second = h.load("Second".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);

        h.submit_save(SaveRequest {
            character_id: first,
            snapshot: at(11),
            audit: Vec::new(),
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        while store.save_attempts.load(Ordering::SeqCst) == 0 {
            assert!(
                Instant::now() < deadline,
                "actor never attempted the first character save"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        let waiting_handle = h.clone();
        let waiting = tokio::task::spawn_blocking(move || {
            waiting_handle.submit_save(SaveRequest {
                character_id: second,
                snapshot: at(22),
                audit: Vec::new(),
            });
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(
            !waiting.is_finished(),
            "a full snapshot backlog must apply backpressure"
        );

        store.blocked.store(false, Ordering::SeqCst);
        waiting.await.unwrap();
        h.flush().await.unwrap();
        assert_eq!(stored_x(&store, first).await, 11);
        assert_eq!(stored_x(&store, second).await, 22);
        p.shutdown().await;
    }

    #[tokio::test]
    async fn audit_backpressure_waits_for_durable_records_before_accepting_more() {
        let store = Flaky::new().await;
        let cfg = PersistConfig {
            max_pending_audit_entries: 2,
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        store.blocked.store(true, Ordering::SeqCst);

        h.submit_audit(vec![audit(1), audit(2)]);
        let deadline = Instant::now() + Duration::from_secs(2);
        while store.record_attempts.load(Ordering::SeqCst) == 0 {
            assert!(
                Instant::now() < deadline,
                "actor never attempted the first audit write"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        let waiting_handle = h.clone();
        let waiting = tokio::task::spawn_blocking(move || {
            waiting_handle.submit_audit(vec![audit(3)]);
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(
            !waiting.is_finished(),
            "a full audit backlog must apply backpressure"
        );

        store.blocked.store(false, Ordering::SeqCst);
        waiting.await.unwrap();
        h.flush().await.unwrap();

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(count, 3, "all audit entries must be committed");
        p.shutdown().await;
    }

    #[tokio::test]
    async fn standalone_audit_entries_survive_a_failed_store_write() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        store.failing.store(true, Ordering::SeqCst);

        h.submit_audit(vec![audit(12)]);
        assert!(
            h.flush().await.is_err(),
            "flush should report the failed standalone audit write"
        );

        store.failing.store(false, Ordering::SeqCst);
        h.flush().await.unwrap();
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(
            count, 1,
            "the failed standalone audit entry must be retried"
        );
        p.shutdown().await;
    }

    #[tokio::test]
    async fn save_audit_backpressure_waits_for_durable_records() {
        let store = Flaky::new().await;
        let cfg = PersistConfig {
            max_pending_audit_entries: 2,
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);

        h.submit_save(SaveRequest {
            character_id: id,
            snapshot: at(77),
            audit: vec![audit_for(Some(id), 1), audit_for(Some(id), 2)],
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        while store.save_attempts.load(Ordering::SeqCst) == 0 {
            assert!(
                Instant::now() < deadline,
                "actor never attempted the character save"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        let waiting_handle = h.clone();
        let waiting = tokio::task::spawn_blocking(move || {
            waiting_handle.submit_audit(vec![audit(3)]);
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(
            !waiting.is_finished(),
            "a full audit backlog must apply backpressure"
        );

        store.blocked.store(false, Ordering::SeqCst);
        waiting.await.unwrap();
        h.flush().await.unwrap();
        assert_eq!(stored_x(&store, id).await, 77);
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(
            count, 3,
            "all save and standalone audit entries must be committed"
        );
        p.shutdown().await;
    }

    #[tokio::test]
    async fn shutdown_releases_a_producer_waiting_for_audit_capacity() {
        let store = Flaky::new().await;
        let cfg = PersistConfig {
            max_pending_audit_entries: 1,
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        store.blocked.store(true, Ordering::SeqCst);

        h.submit_audit(vec![audit(1)]);
        let deadline = Instant::now() + Duration::from_secs(2);
        while store.record_attempts.load(Ordering::SeqCst) == 0 {
            assert!(
                Instant::now() < deadline,
                "actor never attempted the first audit write"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        let waiting_handle = h.clone();
        let waiting = tokio::task::spawn_blocking(move || {
            waiting_handle.submit_audit(vec![audit(2)]);
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(
            !waiting.is_finished(),
            "the producer should wait while the audit budget is full"
        );

        // TickHandle::shutdown signals this before joining the tick thread.
        h.begin_draining();
        tokio::time::timeout(Duration::from_secs(2), waiting)
            .await
            .expect("shutdown did not release the tick thread")
            .unwrap();

        store.blocked.store(false, Ordering::SeqCst);
        h.flush().await.unwrap();
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(count, 2, "the final tick's audit entry must not be lost");
        p.shutdown().await;
    }

    #[tokio::test]
    async fn failing_store_is_retried_until_the_save_lands() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.failing.store(true, Ordering::SeqCst);
        h.submit_save(SaveRequest {
            audit: vec![audit_for(Some(id), 9)],
            character_id: id,
            snapshot: at(77),
        });
        assert!(h.flush().await.is_err(), "flush reports the failure");
        // A load must not hand out the stale copy while the newer save is unwritten.
        assert!(matches!(
            h.load("Bob".into(), at(0)).await,
            Err(PersistError::Store(_))
        ));
        store.failing.store(false, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(5);
        while stored_x(&store, id).await != 77 {
            assert!(Instant::now() < deadline, "save never landed");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let (audit_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(
            audit_count, 1,
            "audit entry survives a failed save and retry"
        );
        p.shutdown().await;
    }

    #[tokio::test]
    async fn a_failed_inflight_save_merges_with_a_newer_queued_save_without_leaking_capacity() {
        let store = Flaky::new().await;
        let cfg = PersistConfig {
            max_pending_saves: 2,
            retry_interval: Duration::from_secs(30),
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);
        store.failing.store(true, Ordering::SeqCst);

        h.submit_save(SaveRequest {
            character_id: id,
            snapshot: at(77),
            audit: vec![audit_for(Some(id), 1)],
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        while store.save_attempts.load(Ordering::SeqCst) == 0 {
            assert!(
                Instant::now() < deadline,
                "actor never attempted the first save"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }

        h.submit_save(SaveRequest {
            character_id: id,
            snapshot: at(88),
            audit: vec![audit_for(Some(id), 2)],
        });
        assert_eq!(h.pending.lock().save_entries, 2);

        store.blocked.store(false, Ordering::SeqCst);
        assert!(
            h.flush().await.is_err(),
            "the first in-flight save should fail"
        );
        assert_eq!(
            h.pending.lock().save_entries,
            1,
            "the failed save is coalesced into the newer queued snapshot"
        );

        store.failing.store(false, Ordering::SeqCst);
        h.flush().await.unwrap();
        assert_eq!(stored_x(&store, id).await, 88);
        assert_eq!(
            h.pending.lock().save_entries,
            0,
            "all save capacity is released"
        );
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM item_audit WHERE character_id = ?")
                .bind(id)
                .fetch_one(store.inner.pool())
                .await
                .unwrap();
        assert_eq!(count, 2);
        p.shutdown().await;
    }

    #[tokio::test]
    async fn dropping_all_handles_drains_pending_saves_after_database_recovery() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(
            store.clone(),
            PersistConfig {
                retry_interval: Duration::from_millis(10),
                shutdown_attempts: 5,
                ..fast()
            },
        );
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.failing.store(true, Ordering::SeqCst);
        h.submit_save(SaveRequest {
            character_id: id,
            snapshot: at(88),
            audit: vec![audit_for(Some(id), 8)],
        });
        assert!(
            h.flush().await.is_err(),
            "the initial database write should fail"
        );

        store.failing.store(false, Ordering::SeqCst);
        drop(h);
        drop(p); // Closing the command channel must still drain the retained write.

        let deadline = Instant::now() + Duration::from_secs(5);
        while stored_x(&store, id).await != 88 {
            assert!(
                Instant::now() < deadline,
                "channel-close drain did not save the character"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM item_audit WHERE character_id = ?")
                .bind(id)
                .fetch_one(store.inner.pool())
                .await
                .unwrap();
        assert_eq!(
            count, 1,
            "the audit entry must survive a channel-close drain"
        );
    }

    #[tokio::test]
    async fn a_load_right_after_recovery_writes_pending_saves_first() {
        let store = Flaky::new().await;
        // A long retry interval: only the load itself can push the pending save out in time.
        let cfg = PersistConfig {
            retry_interval: Duration::from_secs(30),
            ..fast()
        };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.failing.store(true, Ordering::SeqCst);
        h.submit_save(SaveRequest {
            audit: Vec::new(),
            character_id: id,
            snapshot: at(88),
        });
        assert!(h.flush().await.is_err());
        store.failing.store(false, Ordering::SeqCst);
        let again = h.load("Bob".into(), at(0)).await.unwrap();
        assert_eq!(again.snapshot, at(88));
        p.shutdown().await;
    }

    #[tokio::test]
    async fn repeated_saves_for_one_character_coalesce_while_store_is_blocked() {
        // This tests per-character coalescing, not the queue capacity. A distinct-character backlog is covered above.
        let store = Flaky::new().await;
        let cfg = PersistConfig { queue: 2, ..fast() };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);
        let started = Instant::now();
        for i in 0..5_000 {
            h.submit_save(SaveRequest {
                audit: Vec::new(),
                character_id: id,
                snapshot: at(i),
            });
        }
        assert!(started.elapsed() < Duration::from_secs(2));
        store.blocked.store(false, Ordering::SeqCst);
        p.shutdown().await;
        assert_eq!(stored_x(&store, id).await, 4_999);
    }

    #[tokio::test]
    async fn unreadable_character_is_reported_and_no_new_one_is_created() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        sqlx::query("UPDATE characters SET data = '{corrupt' WHERE id = ?")
            .bind(id)
            .execute(store.inner.pool())
            .await
            .unwrap();
        let err = h.load("Bob".into(), at(0)).await.unwrap_err();
        assert!(matches!(err, PersistError::Unreadable(_)), "{err:?}");
        let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM characters")
            .fetch_one(store.inner.pool())
            .await
            .unwrap();
        assert_eq!(n, 1);
        p.shutdown().await;
    }

    #[tokio::test]
    async fn handles_report_unavailable_after_shutdown() {
        let (h, p) = Persistence::start_with(Flaky::new().await, fast());
        p.shutdown().await;
        assert_eq!(
            h.load("Bob".into(), at(0)).await,
            Err(PersistError::Unavailable)
        );
        h.submit_save(SaveRequest {
            audit: Vec::new(),
            character_id: 1,
            snapshot: at(1),
        }); // must not panic
    }
}
