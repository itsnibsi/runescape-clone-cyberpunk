//! The persistence actor: the only task that touches the database, fed by an ordered command queue.
//!
//! * The tick thread never waits on IO: [`PersistHandle::try_save`] is synchronous, never blocks and never fails the
//!   caller. Saves are coalesced per character in a shared map (newest wins), so memory is bounded by the number of
//!   characters no matter how slow the database is.
//! * Ordering: before the actor handles *any* command it writes every pending save. A load queued after a save
//!   therefore always sees it (logout then immediate login returns the fresh position).
//! * A failing database is retried every `retry_interval`, logged at `error`, and never drops a save. A load that
//!   would return a character with an unwritten save is refused instead of returning stale data.

use super::moderation::{ModerationRepo, Person, Report, Sanction, Standing};
use super::offers::{OffersSnapshot, TradeRecord};
use super::snapshot::{CharacterSnapshot, SnapshotError};
use super::{AccountRepo, AuditEntry, CharacterRepo, LoadedCharacter, StoreError};
use crate::numbers::NUMBERS;
use shared::names::canonical_key;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tracing::{error, warn};

/// What is to be written about one character. Offers go with or without the character itself, since they fill while
/// their owner is away.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SaveRequest {
    pub character_id: i64,
    pub snapshot: Option<CharacterSnapshot>,
    /// Everything they have at the Exchange.
    pub offers: Option<OffersSnapshot>,
    /// Exchange trades this save makes real.
    pub trades: Vec<TradeRecord>,
    /// Item movements this save accounts for.
    pub audit: Vec<AuditEntry>,
    /// A character whose save this one must be written with, in one transaction, or not at all: what passed between
    /// them in a trade is in both.
    pub with: Option<i64>,
}

#[cfg(test)]
impl SaveRequest {
    /// The character as this save has it, for tests.
    pub fn snapshot(&self) -> &CharacterSnapshot {
        self.snapshot.as_ref().expect("a save of the character")
    }
}

/// What waits to be written about one character. A newer snapshot or newer offers replace older unwritten ones; every
/// line of the logs is kept.
#[derive(Default)]
struct Unwritten {
    snapshot: Option<CharacterSnapshot>,
    offers: Option<OffersSnapshot>,
    trades: Vec<TradeRecord>,
    audit: Vec<AuditEntry>,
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
    /// Attempts made to write remaining saves during shutdown before giving up (logged).
    pub shutdown_attempts: u32,
}

impl Default for PersistConfig {
    fn default() -> Self {
        Self {
            queue: 256,
            retry_interval: Duration::from_millis(500),
            shutdown_attempts: 5,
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
    PasswordHash {
        key: String,
        reply: oneshot::Sender<Result<Option<String>, PersistError>>,
    },
    CreateAccount {
        name: String,
        password_hash: String,
        reply: oneshot::Sender<Result<bool, PersistError>>,
    },
    Standing {
        key: String,
        reply: oneshot::Sender<Result<Standing, PersistError>>,
    },
    Person {
        key: String,
        reply: oneshot::Sender<Result<Option<Person>, PersistError>>,
    },
    Sanction {
        person: Person,
        line: Sanction,
        reply: oneshot::Sender<Result<(), PersistError>>,
    },
    RecordOf {
        account_id: i64,
        reply: oneshot::Sender<Result<Vec<Sanction>, PersistError>>,
    },
    FileReport {
        reporter: i64,
        reported: i64,
        words: String,
        said: Vec<String>,
        most: u32,
        reply: oneshot::Sender<Result<bool, PersistError>>,
    },
    OpenReports {
        limit: u32,
        reply: oneshot::Sender<Result<(Vec<Report>, u64), PersistError>>,
    },
    CloseReport {
        id: i64,
        by: String,
        reply: oneshot::Sender<Result<bool, PersistError>>,
    },
    LogAct {
        by: String,
        act: &'static str,
        target: String,
        detail: String,
        reply: oneshot::Sender<Result<(), PersistError>>,
    },
    Shutdown,
}

/// Not yet written: the newest of each character with every log line since the last write.
#[derive(Default)]
struct Queued {
    saves: BTreeMap<i64, Unwritten>,
    log: Vec<AuditEntry>,
    /// Characters whose unwritten saves go in one transaction: each of a group maps to all of it.
    together: BTreeMap<i64, BTreeSet<i64>>,
}

#[derive(Default)]
struct Pending(Mutex<Queued>);

impl Queued {
    fn is_empty(&self) -> bool {
        self.saves.is_empty() && self.log.is_empty()
    }

    /// Make `a` and `b`, with everyone either is already bound to, one group.
    fn bind(&mut self, a: i64, b: i64) {
        let mut group = BTreeSet::from([a, b]);
        for id in [a, b] {
            group.extend(self.together.get(&id).into_iter().flatten());
        }
        for &id in &group {
            self.together.insert(id, group.clone());
        }
    }

    /// Take out the next save with every save that must go with it.
    fn next_group(&mut self) -> Vec<SaveRequest> {
        let Some(&first) = self.saves.keys().next() else {
            return Vec::new();
        };
        let group = (self.together.get(&first).cloned()).unwrap_or_else(|| [first].into());
        group
            .iter()
            .filter_map(|&id| {
                self.together.remove(&id);
                let held = self.saves.remove(&id)?;
                Some(SaveRequest {
                    character_id: id,
                    snapshot: held.snapshot,
                    offers: held.offers,
                    trades: held.trades,
                    audit: held.audit,
                    with: None,
                })
            })
            .collect()
    }

    /// Return a group that could not be written, keeping anything newer that arrived meanwhile, older lines first.
    fn put_back(&mut self, group: Vec<SaveRequest>) {
        let ids: Vec<i64> = group.iter().map(|s| s.character_id).collect();
        for save in group {
            let entry = self.saves.entry(save.character_id).or_default();
            entry.snapshot = entry.snapshot.take().or(save.snapshot);
            entry.offers = entry.offers.take().or(save.offers);
            entry.trades.splice(0..0, save.trades);
            entry.audit.splice(0..0, save.audit);
        }
        for pair in ids.windows(2) {
            self.bind(pair[0], pair[1]);
        }
    }
}

impl Pending {
    fn lock(&self) -> std::sync::MutexGuard<'_, Queued> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }
}

/// A save/record batch forwarded instead of written locally (used by realm regions).
#[derive(Clone, Debug)]
pub enum ForwardMsg {
    Save(Vec<SaveRequest>),
    Record(Vec<AuditEntry>),
    /// This connection's character has actually left the world (a lingering character taken out, or one that
    /// left at once) and its final save is already queued ahead of this in the same channel: the name claim
    /// may be released now. Realm regions only; a local handle ignores it.
    Gone(u64),
}

/// Cheap to clone; shared by the tick thread and the connection tasks.
#[derive(Clone)]
pub struct PersistHandle {
    inner: PersistInner,
}

#[derive(Clone)]
enum PersistInner {
    Local {
        tx: mpsc::Sender<Command>,
        pending: Arc<Pending>,
    },
    Forward {
        tx: std::sync::mpsc::SyncSender<ForwardMsg>,
    },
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
        S: AccountRepo + CharacterRepo + ModerationRepo + Send + Sync + 'static,
    {
        Self::start_with(store, PersistConfig::default())
    }

    pub fn start_with<S>(store: S, cfg: PersistConfig) -> (PersistHandle, Persistence)
    where
        S: AccountRepo + CharacterRepo + ModerationRepo + Send + Sync + 'static,
    {
        let (tx, rx) = mpsc::channel(cfg.queue.max(1));
        let pending = Arc::new(Pending::default());
        let task = tokio::spawn(run(store, pending.clone(), rx, cfg));
        (
            PersistHandle {
                inner: PersistInner::Local {
                    tx: tx.clone(),
                    pending,
                },
            },
            Persistence { tx, task },
        )
    }

    /// Write everything still pending, answer queued commands, then stop. Handles keep working only as far as
    /// `try_save` (which then just queues nothing) and report [`PersistError::Unavailable`] for loads.
    pub async fn shutdown(self) {
        let _ = self.tx.send(Command::Shutdown).await;
        let _ = self.task.await;
    }

    /// Stop where it is, writing nothing more: the process dying.
    #[cfg(test)]
    pub async fn kill(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

impl PersistHandle {
    /// A handle that forwards saves/records to another process (realm region mode).
    pub fn forwarding(tx: std::sync::mpsc::SyncSender<ForwardMsg>) -> Self {
        Self {
            inner: PersistInner::Forward { tx },
        }
    }

    fn local(&self) -> Result<(&mpsc::Sender<Command>, &Arc<Pending>), PersistError> {
        match &self.inner {
            PersistInner::Local { tx, pending } => Ok((tx, pending)),
            PersistInner::Forward { .. } => Err(PersistError::Unavailable),
        }
    }

    /// Log in: find or create the account and character for `name` (already validated), returning the saved state,
    /// or `spawn` for a new character. Sees every `try_save` made before this call.
    pub async fn load(
        &self,
        name: String,
        spawn: CharacterSnapshot,
    ) -> Result<LoadedCharacter, PersistError> {
        let (reply, rx) = oneshot::channel();
        let (tx, _) = self.local()?;
        tx.send(Command::Load {
            name,
            spawn: Box::new(spawn),
            reply,
        })
        .await
        .map_err(|_| PersistError::Unavailable)?;
        rx.await.map_err(|_| PersistError::Unavailable)?
    }

    /// The stored password hash for `name` (already validated); `None` if there is no such account or it has none.
    pub async fn password_hash(&self, name: &str) -> Result<Option<String>, PersistError> {
        let (reply, rx) = oneshot::channel();
        let key = canonical_key(name);
        self.ask(Command::PasswordHash { key, reply }, rx).await
    }

    /// Make an account for `name` (already validated). `false` if the name is taken.
    pub async fn create_account(
        &self,
        name: String,
        password_hash: String,
    ) -> Result<bool, PersistError> {
        let (reply, rx) = oneshot::channel();
        let command = Command::CreateAccount {
            name,
            password_hash,
            reply,
        };
        self.ask(command, rx).await
    }

    /// The rank of the account for `name` (already validated) and what holds against it now.
    pub async fn standing(&self, name: &str) -> Result<Standing, PersistError> {
        let (reply, rx) = oneshot::channel();
        let key = canonical_key(name);
        self.ask(Command::Standing { key, reply }, rx).await
    }

    /// The account for `name`, if there is one.
    pub async fn person(&self, name: &str) -> Result<Option<Person>, PersistError> {
        let (reply, rx) = oneshot::channel();
        let key = canonical_key(name);
        self.ask(Command::Person { key, reply }, rx).await
    }

    /// Add a line to an account's record and the log.
    pub async fn sanction(&self, person: Person, line: Sanction) -> Result<(), PersistError> {
        let (reply, rx) = oneshot::channel();
        let command = Command::Sanction {
            person,
            line,
            reply,
        };
        self.ask(command, rx).await
    }

    /// An account's record, oldest first.
    pub async fn record_of(&self, account_id: i64) -> Result<Vec<Sanction>, PersistError> {
        let (reply, rx) = oneshot::channel();
        self.ask(Command::RecordOf { account_id, reply }, rx).await
    }

    /// Keep a report, unless the reporter has `most` open already.
    pub async fn file_report(
        &self,
        (reporter, reported): (i64, i64),
        words: String,
        said: Vec<String>,
        most: u32,
    ) -> Result<bool, PersistError> {
        let (reply, rx) = oneshot::channel();
        let command = Command::FileReport {
            reporter,
            reported,
            words,
            said,
            most,
            reply,
        };
        self.ask(command, rx).await
    }

    /// The oldest `limit` open reports, and how many are open in all.
    pub async fn open_reports(&self, limit: u32) -> Result<(Vec<Report>, u64), PersistError> {
        let (reply, rx) = oneshot::channel();
        self.ask(Command::OpenReports { limit, reply }, rx).await
    }

    /// `false` if there is no open report of that number.
    pub async fn close_report(&self, id: i64, by: String) -> Result<bool, PersistError> {
        let (reply, rx) = oneshot::channel();
        self.ask(Command::CloseReport { id, by, reply }, rx).await
    }

    /// A line of the operators' log for an act that changes nothing else.
    pub async fn log_act(
        &self,
        by: String,
        act: &'static str,
        target: String,
        detail: String,
    ) -> Result<(), PersistError> {
        let (reply, rx) = oneshot::channel();
        let command = Command::LogAct {
            by,
            act,
            target,
            detail,
            reply,
        };
        self.ask(command, rx).await
    }

    async fn ask<T>(
        &self,
        command: Command,
        rx: oneshot::Receiver<Result<T, PersistError>>,
    ) -> Result<T, PersistError> {
        let (tx, _) = self.local()?;
        tx.send(command)
            .await
            .map_err(|_| PersistError::Unavailable)?;
        rx.await.map_err(|_| PersistError::Unavailable)?
    }

    /// Queue a save. Never blocks and never fails: a newer save for the same character replaces an unwritten older
    /// one, and a failing database is retried by the actor.
    pub fn try_save(&self, req: SaveRequest) {
        self.try_save_all(vec![req]);
    }

    /// The same for several at once, oldest first. The actor sees all or none of them, which is what keeps the two
    /// saves of a trade ([`SaveRequest::with`]) together: give both in one call.
    pub fn try_save_all(&self, saves: Vec<SaveRequest>) {
        if saves.is_empty() {
            return;
        }
        match &self.inner {
            PersistInner::Forward { tx } => {
                match tx.try_send(ForwardMsg::Save(saves)) {
                    Ok(()) => {}
                    Err(std::sync::mpsc::TrySendError::Full(msg)) => {
                        // Block rather than lose a save.
                        if tx.send(msg).is_err() {
                            warn!("save forwarded after the realm channel stopped");
                        }
                    }
                    Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                        warn!("save forwarded after the realm channel stopped");
                    }
                }
            }
            PersistInner::Local { tx: _, pending } => {
                {
                    let mut queued = pending.lock();
                    for req in saves {
                        if let Some(other) = req.with {
                            queued.bind(req.character_id, other);
                        }
                        let entry = queued.saves.entry(req.character_id).or_default();
                        entry.snapshot = req.snapshot.or(entry.snapshot.take());
                        entry.offers = req.offers.or(entry.offers.take());
                        entry.trades.extend(req.trades);
                        entry.audit.extend(req.audit);
                    }
                    NUMBERS.set_unwritten(queued.saves.len());
                }
                self.wake();
            }
        }
    }

    /// Queue log lines that belong to no save. Never blocks.
    pub fn try_record(&self, audit: Vec<AuditEntry>) {
        if !audit.is_empty() {
            match &self.inner {
                PersistInner::Forward { tx } => match tx.try_send(ForwardMsg::Record(audit)) {
                    Ok(()) => {}
                    Err(std::sync::mpsc::TrySendError::Full(msg)) => {
                        let _ = tx.send(msg);
                    }
                    Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {}
                },
                PersistInner::Local { pending, .. } => {
                    pending.lock().log.extend(audit);
                    self.wake();
                }
            }
        }
    }

    /// Note that a connection's character has left the world for good. Forwarded handles pass it on in order
    /// after the saves queued before it; a local handle needs nothing (the tick releases its own claim).
    pub fn note_gone(&self, session: u64) {
        let PersistInner::Forward { tx } = &self.inner else {
            return;
        };
        match tx.try_send(ForwardMsg::Gone(session)) {
            Ok(()) => {}
            Err(std::sync::mpsc::TrySendError::Full(msg)) => {
                // Block rather than lose it: a claim stuck forever is worse than a late one.
                if tx.send(msg).is_err() {
                    warn!("gone note forwarded after the realm channel stopped");
                }
            }
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                warn!("gone note forwarded after the realm channel stopped");
            }
        }
    }

    fn wake(&self) {
        let PersistInner::Local { tx, .. } = &self.inner else {
            return;
        };
        // If the queue is full the actor has plenty to do and will write pending saves before each command.
        match tx.try_send(Command::Wake) {
            Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => {}
            Err(mpsc::error::TrySendError::Closed(_)) => {
                warn!("save queued after the persistence actor stopped");
            }
        }
    }

    /// Wait until every save made so far has been written. `Err` if the database is failing.
    pub async fn flush(&self) -> Result<(), PersistError> {
        let (reply, rx) = oneshot::channel();
        let (tx, _) = self.local()?;
        tx.send(Command::Flush(reply))
            .await
            .map_err(|_| PersistError::Unavailable)?;
        rx.await.map_err(|_| PersistError::Unavailable)?
    }

    #[cfg(test)]
    pub(crate) fn pending_save_count(&self) -> usize {
        match &self.inner {
            PersistInner::Local { pending, .. } => pending.lock().saves.len(),
            PersistInner::Forward { .. } => 0,
        }
    }
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| shared::numeric::sat_i64(d.as_secs()))
}

struct Actor<S> {
    store: S,
    pending: Arc<Pending>,
    retry_interval: Duration,
    /// After a failed write, opportunistic writes (wake-ups) wait until this instant.
    backoff_until: Option<Instant>,
}

impl<S: AccountRepo + CharacterRepo + ModerationRepo> Actor<S> {
    /// Write all pending saves. Returns whether everything was written. `force` ignores the retry backoff.
    async fn write_pending(&mut self, force: bool) -> bool {
        if !force && self.backoff_until.is_some_and(|t| Instant::now() < t) {
            return self.pending.lock().is_empty();
        }
        let log = std::mem::take(&mut self.pending.lock().log);
        if !log.is_empty()
            && let Err(e) = self.store.record(&log, unix_now()).await
        {
            error!(error = %e, "writing the item log failed; will retry");
            self.pending.lock().log.splice(0..0, log);
            self.backoff_until = Some(Instant::now() + self.retry_interval);
            return false;
        }
        loop {
            let group = self.pending.lock().next_group();
            let written = match group.as_slice() {
                [] => {
                    self.backoff_until = None;
                    return true;
                }
                [
                    SaveRequest {
                        character_id,
                        snapshot: Some(snapshot),
                        offers: None,
                        trades,
                        audit,
                        ..
                    },
                ] if trades.is_empty() => {
                    self.store
                        .save(*character_id, snapshot, audit, unix_now())
                        .await
                }
                all => self.store.save_all(all, unix_now()).await,
            };
            if let Err(e) = written {
                let ids: Vec<i64> = group.iter().map(|s| s.character_id).collect();
                error!(character_ids = ?ids, error = %e, "saving failed; will retry");
                self.pending.lock().put_back(group);
                self.backoff_until = Some(Instant::now() + self.retry_interval);
                return false;
            }
            NUMBERS.set_unwritten(self.pending.lock().saves.len());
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
            Command::PasswordHash { key, reply } => {
                let found = self.store.password_hash(&key).await;
                let _ = reply.send(found.map_err(to_persist_error));
            }
            Command::CreateAccount {
                name,
                password_hash,
                reply,
            } => {
                let key = canonical_key(&name);
                let made = self
                    .store
                    .create_account(&name, &key, &password_hash, unix_now())
                    .await;
                let _ = reply.send(made.map_err(to_persist_error));
            }
            Command::Standing { key, reply } => {
                let found = self.store.standing(&key, unix_now()).await;
                let _ = reply.send(found.map_err(to_persist_error));
            }
            Command::Person { key, reply } => {
                let found = self.store.person(&key).await;
                let _ = reply.send(found.map_err(to_persist_error));
            }
            Command::Sanction {
                person,
                line,
                reply,
            } => {
                let done = self.store.sanction(&person, &line).await;
                let _ = reply.send(done.map_err(to_persist_error));
            }
            Command::RecordOf { account_id, reply } => {
                let found = self.store.record_of(account_id).await;
                let _ = reply.send(found.map_err(to_persist_error));
            }
            Command::FileReport {
                reporter,
                reported,
                words,
                said,
                most,
                reply,
            } => {
                let kept = self
                    .store
                    .file_report(reporter, reported, &words, &said, most, unix_now())
                    .await;
                let _ = reply.send(kept.map_err(to_persist_error));
            }
            Command::OpenReports { limit, reply } => {
                let found = self.store.open_reports(limit).await;
                let _ = reply.send(found.map_err(to_persist_error));
            }
            Command::CloseReport { id, by, reply } => {
                let done = self.store.close_report(id, &by, unix_now()).await;
                let _ = reply.send(done.map_err(to_persist_error));
            }
            Command::LogAct {
                by,
                act,
                target,
                detail,
                reply,
            } => {
                let done = self
                    .store
                    .log_act(&by, act, &target, &detail, unix_now())
                    .await;
                let _ = reply.send(done.map_err(to_persist_error));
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
        let unwritten =
            (self.pending.lock().saves.get(&loaded.id)).is_some_and(|held| held.snapshot.is_some());
        if unwritten {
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

async fn run<S>(
    store: S,
    pending: Arc<Pending>,
    mut rx: mpsc::Receiver<Command>,
    cfg: PersistConfig,
) where
    S: AccountRepo + CharacterRepo + ModerationRepo + Send + Sync + 'static,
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
                let mut attempts = 0;
                while !actor.write_pending(true).await {
                    attempts += 1;
                    if attempts >= cfg.shutdown_attempts {
                        let lost = actor.pending.lock().saves.len();
                        error!(lost, "shutting down with unsaved characters");
                        break;
                    }
                    tokio::time::sleep(cfg.retry_interval).await;
                }
                return;
            }
            Some(cmd) => actor.handle(cmd).await,
        }
    }
    actor.write_pending(true).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::offers::Offer;
    use crate::persist::{ExchangeRepo, SqliteStore};
    use shared::coords::TileCoord;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    fn at(x: i32) -> CharacterSnapshot {
        CharacterSnapshot {
            position: TileCoord::new(x, 32, 0),
            layout: String::new(),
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
        }
    }

    /// A real in-memory store with switches for blocking and failing writes, and a write counter.
    #[derive(Clone)]
    struct Flaky {
        inner: SqliteStore,
        blocked: Arc<AtomicBool>,
        failing: Arc<AtomicBool>,
        writes: Arc<AtomicUsize>,
    }

    impl Flaky {
        async fn new() -> Self {
            Self {
                inner: SqliteStore::open(Path::new(":memory:")).await.unwrap(),
                blocked: Arc::default(),
                failing: Arc::default(),
                writes: Arc::default(),
            }
        }
    }

    crate::persist::moderation::forward_moderation!(Flaky);

    impl AccountRepo for Flaky {
        async fn find_or_create(
            &self,
            username: &str,
            key: &str,
            now: i64,
        ) -> Result<super::super::Account, StoreError> {
            self.inner.find_or_create(username, key, now).await
        }

        async fn password_hash(&self, key: &str) -> Result<Option<String>, StoreError> {
            self.inner.password_hash(key).await
        }

        async fn create_account(
            &self,
            username: &str,
            key: &str,
            hash: &str,
            now: i64,
        ) -> Result<bool, StoreError> {
            self.inner.create_account(username, key, hash, now).await
        }
    }

    impl CharacterRepo for Flaky {
        async fn record(&self, audit: &[AuditEntry], now: i64) -> Result<(), StoreError> {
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

        async fn save_all(&self, saves: &[SaveRequest], now: i64) -> Result<(), StoreError> {
            if self.failing.load(Ordering::SeqCst) {
                return Err(StoreError::NoSuchCharacter(-1));
            }
            self.inner.save_all(saves, now).await
        }

        async fn save(
            &self,
            id: i64,
            snapshot: &CharacterSnapshot,
            audit: &[AuditEntry],
            now: i64,
        ) -> Result<(), StoreError> {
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
        h.try_save(SaveRequest {
            character_id: c.id,
            snapshot: Some(at(50)),
            ..SaveRequest::default()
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
                    h.try_save(SaveRequest {
                        character_id: c.id,
                        snapshot: Some(at(k)),
                        ..SaveRequest::default()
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
            h.try_save(SaveRequest {
                character_id: *id,
                snapshot: Some(at(100 + i32::try_from(i).unwrap())),
                ..SaveRequest::default()
            });
        }
        store.blocked.store(false, Ordering::SeqCst);
        p.shutdown().await;
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(stored_x(&store, *id).await, 100 + i32::try_from(i).unwrap());
        }
    }

    #[tokio::test]
    async fn saves_for_a_blocked_store_coalesce_to_the_newest() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);
        for i in 1..=10_000 {
            h.try_save(SaveRequest {
                character_id: id,
                snapshot: Some(at(i)),
                ..SaveRequest::default()
            });
        }
        assert!(h.pending_save_count() <= 1, "bounded memory");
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
    async fn failing_store_is_retried_until_the_save_lands() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.failing.store(true, Ordering::SeqCst);
        h.try_save(SaveRequest {
            character_id: id,
            snapshot: Some(at(77)),
            ..SaveRequest::default()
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
        p.shutdown().await;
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
        h.try_save(SaveRequest {
            character_id: id,
            snapshot: Some(at(88)),
            ..SaveRequest::default()
        });
        assert!(h.flush().await.is_err());
        store.failing.store(false, Ordering::SeqCst);
        let again = h.load("Bob".into(), at(0)).await.unwrap();
        assert_eq!(again.snapshot, at(88));
        p.shutdown().await;
    }

    #[tokio::test]
    async fn try_save_never_blocks_even_with_a_full_queue() {
        let store = Flaky::new().await;
        let cfg = PersistConfig { queue: 2, ..fast() };
        let (h, p) = Persistence::start_with(store.clone(), cfg);
        let id = h.load("Bob".into(), at(0)).await.unwrap().id;
        store.blocked.store(true, Ordering::SeqCst);
        let started = Instant::now();
        for i in 0..5_000 {
            h.try_save(SaveRequest {
                character_id: id,
                snapshot: Some(at(i)),
                ..SaveRequest::default()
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
        h.try_save(SaveRequest {
            character_id: 1,
            snapshot: Some(at(1)),
            ..SaveRequest::default()
        }); // must not panic
    }

    #[tokio::test]
    async fn saves_bound_together_are_written_together_or_not_at_all() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let a = h.load("Ann".into(), at(0)).await.unwrap().id;
        let b = h.load("Bob".into(), at(0)).await.unwrap().id;
        let c = h.load("Cyd".into(), at(0)).await.unwrap().id;
        let save = |id, x, with| SaveRequest {
            character_id: id,
            snapshot: Some(at(x)),
            with,
            ..SaveRequest::default()
        };
        // Cyd's row is gone, so anything bound to it cannot be written, and nothing bound to it is.
        sqlx::query("DELETE FROM characters WHERE id = ?")
            .bind(c)
            .execute(store.inner.pool())
            .await
            .unwrap();
        h.try_save_all(vec![save(a, 1, Some(b)), save(b, 2, Some(a))]);
        h.try_save_all(vec![save(b, 3, Some(c)), save(c, 3, Some(b))]);
        assert!(h.flush().await.is_err());
        for id in [a, b] {
            assert_eq!(stored_x(&store, id).await, 0, "{id}");
        }
        p.shutdown().await;
    }

    fn offers(order: u64) -> OffersSnapshot {
        OffersSnapshot {
            offers: vec![(
                0,
                Offer {
                    buying: false,
                    item: 1,
                    price: 2,
                    quantity: 3,
                    traded: 0,
                    order,
                    items: 0,
                    scrip: 0,
                    off: false,
                },
            )],
            bought: Vec::new(),
        }
    }

    fn placing(id: i64, x: i32, order: u64) -> SaveRequest {
        SaveRequest {
            character_id: id,
            snapshot: Some(at(x)),
            offers: Some(offers(order)),
            ..SaveRequest::default()
        }
    }

    /// What a fill against somebody who is away writes about them.
    fn filled(id: i64, order: u64, with: i64) -> SaveRequest {
        SaveRequest {
            character_id: id,
            offers: Some(offers(order)),
            with: Some(with),
            ..SaveRequest::default()
        }
    }

    async fn stored_order(store: &Flaky, id: i64) -> Option<u64> {
        let all = store.inner.load_exchange(20).await.unwrap().offers;
        let mine = all.into_iter().find(|(who, _)| *who == id)?;
        Some(mine.1.offers[0].1.order)
    }

    #[tokio::test]
    async fn offers_alone_leave_the_character_as_it_was_and_newer_ones_replace_older() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let a = h.load("Ann".into(), at(0)).await.unwrap().id;
        h.try_save(placing(a, 7, 1));
        // Filled later, before any of it was written: only the offers are newer.
        h.try_save(SaveRequest {
            character_id: a,
            offers: Some(offers(2)),
            ..SaveRequest::default()
        });
        // And a later save of the character alone keeps the offers.
        h.try_save(SaveRequest {
            character_id: a,
            snapshot: Some(at(9)),
            ..SaveRequest::default()
        });
        h.flush().await.unwrap();
        assert_eq!(stored_x(&store, a).await, 9);
        assert_eq!(stored_order(&store, a).await, Some(2));
        p.shutdown().await;
    }

    #[tokio::test]
    async fn a_fill_binds_the_placing_that_is_still_unwritten() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let a = h.load("Ann".into(), at(0)).await.unwrap().id;
        let b = h.load("Bob".into(), at(0)).await.unwrap().id;
        // Ann's placing waits; Bob fills it, and Bob's row is gone, so nothing of either is written.
        store.failing.store(true, Ordering::SeqCst);
        h.try_save(placing(a, 5, 1));
        assert!(h.flush().await.is_err());
        h.try_save_all(vec![filled(a, 2, b), filled(b, 3, a)]);
        sqlx::query("DELETE FROM characters WHERE id = ?")
            .bind(b)
            .execute(store.inner.pool())
            .await
            .unwrap();
        store.failing.store(false, Ordering::SeqCst);
        assert!(h.flush().await.is_err());
        assert_eq!(stored_x(&store, a).await, 0);
        assert_eq!(stored_order(&store, a).await, None);
        p.shutdown().await;
    }

    #[tokio::test]
    async fn offers_of_somebody_away_do_not_hold_up_their_login() {
        let store = Flaky::new().await;
        let (h, p) = Persistence::start_with(store.clone(), fast());
        let a = h.load("Ann".into(), at(4)).await.unwrap().id;
        store.failing.store(true, Ordering::SeqCst);
        h.try_save(SaveRequest {
            character_id: a,
            offers: Some(offers(1)),
            ..SaveRequest::default()
        });
        assert!(h.flush().await.is_err());
        assert_eq!(h.load("Ann".into(), at(0)).await.unwrap().snapshot, at(4));
        p.shutdown().await;
    }
}
