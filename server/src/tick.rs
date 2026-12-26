//! The tick runner: owns the [`World`] on a dedicated thread and paces it at a fixed interval.
//!
//! Network tasks talk to it only through channels: they send [`NetEvent`]s in, and every connection has a bounded
//! outbound queue the runner fills with `try_send`. The runner never awaits, so a slow socket cannot delay a tick.
//! The wall clock is used here for pacing and diagnostics only; the world never sees it.

use crate::numbers::NUMBERS;
use crate::online::OnlineClaim;
use crate::persist::PersistHandle;
use crate::persist::moderation::Rank;
use crate::repro::Recorder;
use crate::script::Reloader;
use crate::world::orders::{self, Act, Order};
use crate::world::player::{ConnId, PlayerProfile};
use crate::world::{Outbound, World, WorldInput};
use shared::coords::TileCoord;
use shared::names::canonical_key;
use shared::numeric::sat_u64;
use shared::protocol::{ClientMessage, DisconnectReason, ServerMessage};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc as std_mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot, watch};

/// Most network events drained per tick; the rest wait for the next tick (order is kept).
pub const MAX_EVENTS_PER_TICK: usize = 8192;

/// What a login needs to know of the maps; `::reload maps` changes it.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// Of the maps the world runs on.
    pub fingerprint: u64,
    /// Where a new character starts.
    pub spawn: TileCoord,
}

/// What a dev server needs to take up edited scripts and maps.
pub struct Reloading {
    pub reloader: Reloader,
    pub entry: watch::Sender<Entry>,
}

/// The way to one connection: everything it is told in a tick goes as one parcel, so that a crowd coming into view
/// fills one place in the queue and one write to the socket.
pub type Outbox = mpsc::Sender<Vec<ServerMessage>>;

/// How a sign-in found the account: its rank and what is left of a mute, in ticks (`u64::MAX` for ever).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    pub rank: Rank,
    pub mute_ticks: Option<u64>,
}

/// What the network layer tells the tick thread.
// A character arrives once per login; the many small messages after it are what the size matters for.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum NetEvent {
    /// A handshaken connection; `outbound` is the queue the runner sends its messages into.
    Connected {
        conn: ConnId,
        outbound: Outbox,
        /// The logged-in character (loaded by the connection task before this event is sent).
        profile: PlayerProfile,
        /// Keeps the character marked online until its last save has been handed to persistence.
        claim: Option<OnlineClaim>,
        seat: Seat,
    },
    Message {
        conn: ConnId,
        msg: ClientMessage,
    },
    /// Somebody has signed in as a character that is in the world already (canonical name `key`): give it to them. The
    /// answer is whether it was still there; if not it has to be loaded.
    TakeOver {
        conn: ConnId,
        key: String,
        outbound: Outbox,
        reply: oneshot::Sender<bool>,
        seat: Seat,
    },
    /// From the desk, which has written it down already.
    Order(Order),
    Disconnected {
        conn: ConnId,
        /// They said they were going.
        on_purpose: bool,
    },
    /// Realm gate pushed a party membership mirror for loot/credit in this region.
    PartySync {
        conn: ConnId,
        members: Vec<u64>,
    },
}

/// Tick duration limits: over `soft` is a warning, over `hard` (the tick interval) is an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickBudget {
    pub soft: Duration,
    pub hard: Duration,
}

impl Default for TickBudget {
    fn default() -> Self {
        Self {
            soft: Duration::from_millis(50),
            hard: Duration::from_millis(shared::constants::TICK_MS),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetStatus {
    Ok,
    OverSoft,
    OverHard,
}

impl TickBudget {
    pub fn classify(&self, took: Duration) -> BudgetStatus {
        if took > self.hard {
            BudgetStatus::OverHard
        } else if took > self.soft {
            BudgetStatus::OverSoft
        } else {
            BudgetStatus::Ok
        }
    }
}

/// Fixed-rate schedule. On overrun it resets to "now" instead of running the missed ticks back to back.
#[derive(Clone, Copy, Debug)]
pub struct Schedule {
    interval: Duration,
    next: Instant,
}

impl Schedule {
    /// The first tick is due at `start`.
    pub fn new(interval: Duration, start: Instant) -> Self {
        Self {
            interval,
            next: start,
        }
    }

    /// When the next tick is due.
    pub fn due(&self) -> Instant {
        self.next
    }

    /// Call when a tick has finished at `now`. Returns how late the following tick already is
    /// (`Some` means the tick overran its slot and the schedule was reset to `now`).
    pub fn finish_tick(&mut self, now: Instant) -> Option<Duration> {
        self.next += self.interval;
        if now > self.next {
            let late = now - self.next;
            self.next = now;
            Some(late)
        } else {
            None
        }
    }
}

/// Timing of one finished tick.
#[derive(Clone, Copy, Debug)]
pub struct TickReport {
    pub tick: u64,
    pub players: usize,
    pub drain: Duration,
    pub world: Duration,
    pub route: Duration,
    pub total: Duration,
}

/// Emit the tick's timing: `debug` normally, `warn` over the soft budget, `error` over the hard one.
pub fn report_tick(r: &TickReport, budget: &TickBudget) {
    let (tick, players) = (r.tick, r.players);
    let (drain_us, world_us, route_us, total_us) = (
        sat_u64(r.drain.as_micros()),
        sat_u64(r.world.as_micros()),
        sat_u64(r.route.as_micros()),
        sat_u64(r.total.as_micros()),
    );
    match budget.classify(r.total) {
        BudgetStatus::Ok => {
            tracing::debug!(
                tick, players, drain_us, world_us, route_us, total_us, "tick"
            );
        }
        BudgetStatus::OverSoft => {
            tracing::warn!(
                tick,
                players,
                drain_us,
                world_us,
                route_us,
                total_us,
                "tick over soft budget"
            );
        }
        BudgetStatus::OverHard => {
            tracing::error!(
                tick,
                players,
                drain_us,
                world_us,
                route_us,
                total_us,
                "tick over hard budget"
            );
        }
    }
}

/// How many ticks one `DevStats` message covers: a second's worth.
pub const STATS_TICKS: u32 = 10;

/// Adds up tick durations for the dev view.
#[derive(Default)]
pub struct TickStats {
    count: u32,
    sum: Duration,
    max: Duration,
}

impl TickStats {
    /// Take in one tick's duration; every [`STATS_TICKS`]th returns the message to send and starts over.
    pub fn record(&mut self, took: Duration) -> Option<ServerMessage> {
        self.count += 1;
        self.sum += took;
        self.max = self.max.max(took);
        if self.count < STATS_TICKS {
            return None;
        }
        let micros = |d: Duration| u32::try_from(d.as_micros()).unwrap_or(u32::MAX);
        let message = ServerMessage::DevStats {
            tick_avg_us: micros(self.sum / self.count),
            tick_max_us: micros(self.max),
        };
        *self = Self::default();
        Some(message)
    }
}

/// Most ticks one `::tick step` runs: a minute's worth.
const MOST_STEPS: u32 = 600;
/// Fastest `::speed` runs the loop.
const MOST_SPEED: u32 = 20;

/// What `::tick` asks of the loop. It is the runner's business: the world never knows it was held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TickCommand {
    Pause,
    Step(u32),
    Resume,
}

impl TickCommand {
    /// The words after `::tick`; `None` if they make no sense.
    fn parse<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<Self> {
        match words.next()? {
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            "step" => match words.next() {
                None => Some(Self::Step(1)),
                Some(n) => n.parse().ok().map(|n: u32| Self::Step(n.min(MOST_STEPS))),
            },
            _ => None,
        }
    }
}

/// Handle to the running tick thread.
pub struct TickHandle {
    stop: std_mpsc::Sender<()>,
    thread: Option<JoinHandle<()>>,
    ticks: Arc<AtomicU64>,
    players: Arc<AtomicUsize>,
}

impl TickHandle {
    /// Ticks completed so far.
    pub fn ticks_completed(&self) -> u64 {
        self.ticks.load(Ordering::Relaxed)
    }

    /// Players in the world after the latest tick.
    pub fn player_count(&self) -> usize {
        self.players.load(Ordering::Relaxed)
    }

    /// Stop after the current tick, tell every connection the server is shutting down, and join the thread.
    pub fn shutdown(mut self) {
        let _ = self.stop.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub struct TickRunner;

impl TickRunner {
    pub fn spawn(
        world: World,
        events: mpsc::Receiver<NetEvent>,
        interval: Duration,
        budget: TickBudget,
        persist: Option<PersistHandle>,
    ) -> TickHandle {
        Self::spawn_reloading(world, events, interval, budget, persist, None)
    }

    /// [`Self::spawn`], also rereading scripts as they change and maps when asked: for a dev server.
    pub fn spawn_reloading(
        world: World,
        events: mpsc::Receiver<NetEvent>,
        interval: Duration,
        budget: TickBudget,
        persist: Option<PersistHandle>,
        reloading: Option<Reloading>,
    ) -> TickHandle {
        Self::spawn_full(world, events, interval, budget, persist, reloading, None)
    }

    /// [`Self::spawn_reloading`] with somewhere to send what operators ask for (`desk.rs`).
    pub fn spawn_full(
        world: World,
        events: mpsc::Receiver<NetEvent>,
        interval: Duration,
        budget: TickBudget,
        persist: Option<PersistHandle>,
        reloading: Option<Reloading>,
        desk: Option<mpsc::Sender<Act>>,
    ) -> TickHandle {
        let (stop, stop_rx) = std_mpsc::channel();
        let ticks = Arc::new(AtomicU64::new(0));
        let players = Arc::new(AtomicUsize::new(0));
        let stats = world.is_dev().then(TickStats::default);
        let mut recorder = world.is_dev().then(|| Recorder::new(world.seed(), true));
        // What was loaded from the database is not among the inputs.
        if !world.exchange_is_empty()
            && let Some(recorder) = &mut recorder
        {
            recorder.lose_track();
        }
        let state = LoopState {
            stats,
            world,
            events,
            interval,
            budget,
            stop_rx,
            ticks: ticks.clone(),
            players: players.clone(),
            conns: HashMap::new(),
            dropped: Vec::new(),
            persist,
            claims: HashMap::new(),
            leaving: Vec::new(),
            taking_over: Vec::new(),
            desk,
            banned: BTreeMap::new(),
            muted: BTreeMap::new(),
            reloading,
            recorder,
            inputs: Vec::new(),
            paused: false,
            steps: 0,
            speed: 1,
        };
        let thread = std::thread::Builder::new()
            .name("tick".into())
            .spawn(move || state.run())
            .expect("spawn tick thread");
        TickHandle {
            stop,
            thread: Some(thread),
            ticks,
            players,
        }
    }
}

/// A ban as the runner remembers it. By the wall clock, as the database has it.
struct Banned {
    /// `None` for ever.
    until: Option<Instant>,
    why: String,
}

struct LoopState {
    world: World,
    events: mpsc::Receiver<NetEvent>,
    interval: Duration,
    budget: TickBudget,
    stop_rx: std_mpsc::Receiver<()>,
    ticks: Arc<AtomicU64>,
    players: Arc<AtomicUsize>,
    /// Lookup only; never iterated for game logic.
    conns: HashMap<ConnId, Outbox>,
    /// Connections we dropped (full or closed queue); the world is told on the next tick.
    dropped: Vec<ConnId>,
    persist: Option<PersistHandle>,
    /// Online claims, released once the tick that processed the connection's `Leave` has queued its save.
    claims: HashMap<ConnId, OnlineClaim>,
    leaving: Vec<ConnId>,
    /// Asked for a character that is in the world, to be answered after the next tick.
    taking_over: Vec<(ConnId, oneshot::Sender<bool>)>,
    desk: Option<mpsc::Sender<Act>>,
    /// Banned since the server started, by canonical name. A sign-in may have read its standing before the ban was
    /// written and arrive after; it is refused here.
    banned: BTreeMap<String, Banned>,
    /// The same for mutes: the tick each ends on, or `None` for one lifted. Newer than what a sign-in read.
    muted: BTreeMap<String, Option<u64>>,
    /// Only a dev server tells clients how long its ticks take.
    stats: Option<TickStats>,
    reloading: Option<Reloading>,
    /// What the world was given each tick, kept on a dev server for `::trace capture`.
    recorder: Option<Recorder>,
    /// Waiting for the next tick that runs.
    inputs: Vec<WorldInput>,
    /// Held by `::tick pause`: no tick runs unless `steps` says so.
    paused: bool,
    steps: u32,
    /// `::speed`: how many ticks run in the time of one.
    speed: u32,
}

/// How often, in ticks, a dev server looks for edited files.
const RELOAD_EVERY: u64 = 10;

impl LoopState {
    fn reload_scripts(&mut self) {
        let asked = self.world.take_reload_request();
        let Some(Reloading { reloader, .. }) = &mut self.reloading else {
            return;
        };
        if (asked || self.world.tick_count().is_multiple_of(RELOAD_EVERY))
            && let Some(loaded) = reloader.poll(asked)
        {
            self.world.reload(loaded);
            // Scripts changed under the world, not through its inputs.
            if let Some(recorder) = &mut self.recorder {
                recorder.lose_track();
            }
        }
    }

    /// Data or maps edited outside the game are taken up too, once whoever writes them is done, and everyone is told.
    fn reload_files(&mut self) {
        // Not in the same tick as the look at the scripts.
        if self.world.tick_count() % RELOAD_EVERY != RELOAD_EVERY / 2 {
            return;
        }
        let changed = match &mut self.reloading {
            Some(with) => with.reloader.files_changed(),
            None => false,
        };
        if changed {
            let everyone: Vec<ConnId> = self.conns.keys().copied().collect();
            self.reload_data(&everyone);
        }
    }

    fn run(mut self) {
        let mut schedule = Schedule::new(self.interval, Instant::now());
        loop {
            let wait = schedule.due().saturating_duration_since(Instant::now());
            match self.stop_rx.recv_timeout(wait) {
                Err(std_mpsc::RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(std_mpsc::RecvTimeoutError::Disconnected) => break,
            }
            self.reload_scripts();
            self.reload_files();
            self.run_one_tick();
            schedule.interval = self.interval / self.speed;
            if let Some(late) = schedule.finish_tick(Instant::now()) {
                tracing::warn!(
                    late_ms = sat_u64(late.as_millis()),
                    "tick overran its slot; schedule reset"
                );
            }
        }
        for tx in self.conns.values() {
            let _ = tx.try_send(vec![ServerMessage::Disconnect {
                reason: DisconnectReason::ServerShutdown,
            }]);
        }
        // Everyone still in the world is saved where they stand; the persistence actor flushes on its own shutdown.
        self.submit_saves(self.world.saves_for_all());
    }

    fn submit_saves(&self, saves: Vec<crate::persist::SaveRequest>) {
        // In one call, so that the two saves of a trade are never seen apart.
        if let Some(persist) = &self.persist {
            persist.try_save_all(saves);
        }
    }

    fn run_one_tick(&mut self) {
        let started = Instant::now();
        self.drain_events();
        if self.paused {
            if self.steps == 0 {
                return;
            }
            self.steps -= 1;
        }
        let inputs = std::mem::take(&mut self.inputs);
        if let Some(recorder) = &mut self.recorder {
            recorder.record(self.world.tick_count(), &inputs);
        }
        let drained = Instant::now();
        let outbound = self.world.tick(inputs);
        let saves = self.world.drain_saves();
        self.submit_saves(saves);
        let log = self.world.drain_audit();
        if let Some(persist) = &self.persist {
            persist.try_record(log);
        }
        let put_off = self.world.drain_put_off();
        self.hand_over(&put_off);
        let ticked = Instant::now();
        self.route(outbound);
        // Told, and now cut. A character that a fight keeps still holds its name.
        for conn in put_off {
            self.conns.remove(&conn);
            self.leaving.push(conn);
        }
        self.pass_to_desk();
        // Their final saves are queued now, so a relogin can be allowed. A character that stays without its player is
        // still claimed.
        let (world, claims) = (&self.world, &mut self.claims);
        let mut gone: Vec<ConnId> = Vec::new();
        self.leaving.retain(|conn| {
            let still_there = world.player_for(*conn).is_some();
            if !still_there {
                claims.remove(conn);
                gone.push(*conn);
            }
            still_there
        });
        // Realm regions: tell the gate these claims may go now (their final saves were queued above).
        if let Some(persist) = &self.persist {
            for conn in gone {
                persist.note_gone(conn.0);
            }
        }
        let done = Instant::now();

        let tick = self.world.tick_count();
        self.ticks.store(tick, Ordering::Relaxed);
        self.players
            .store(self.world.player_count(), Ordering::Relaxed);
        NUMBERS.tick(done - started, self.budget.soft, self.world.player_count());
        report_tick(
            &TickReport {
                tick,
                players: self.world.player_count(),
                drain: drained - started,
                world: ticked - drained,
                route: done - ticked,
                total: done - started,
            },
            &self.budget,
        );
        if let Some(message) = self.stats.as_mut().and_then(|s| s.record(done - started)) {
            for tx in self.conns.values() {
                let _ = tx.try_send(vec![message.clone()]); // a full queue only misses a reading
            }
        }
    }

    /// Characters that went to another connection this tick: the old one is cut off first, then the new one is told that
    /// it may go on. What the world has said to it already waits in its queue.
    fn hand_over(&mut self, put_off: &[ConnId]) {
        for (old, new) in self.world.drain_taken_over() {
            if let Some(tx) = self.conns.remove(&old) {
                let _ = tx.try_send(vec![ServerMessage::Disconnect {
                    reason: DisconnectReason::TakenOver,
                }]);
            }
            // The claim on the name goes along, so it is never free in between.
            if let Some(claim) = self.claims.remove(&old) {
                self.claims.insert(new, claim);
            }
        }
        for (conn, reply) in std::mem::take(&mut self.taking_over) {
            // Somebody put off in the same tick still has to hear why.
            let given = self.world.player_for(conn).is_some() || put_off.contains(&conn);
            let heard = reply.send(given).is_ok();
            if !given {
                self.conns.remove(&conn);
            } else if !heard {
                // Gone again before it was answered.
                self.conns.remove(&conn);
                self.dropped.push(conn);
            }
        }
    }

    /// Hand what operators asked for to the desk, without waiting for it.
    fn pass_to_desk(&mut self) {
        for act in self.world.drain_acts() {
            let conn = act.conn;
            let sent = self.desk.as_ref().is_some_and(|d| d.try_send(act).is_ok());
            if !sent && let Some(tx) = self.conns.get(&conn) {
                // A full queue only misses the answer.
                let _ = tx.try_send(vec![ServerMessage::GameMessage {
                    text: "Not done: the server is busy.".into(),
                    speaker: None,
                }]);
            }
        }
    }

    /// Turn away somebody who has been banned since their sign-in was looked at. `true` if they were.
    fn refuse_banned(&self, key: &str, outbound: &Outbox) -> bool {
        let Some(ban) = self.banned.get(key) else {
            return false;
        };
        let left = ban
            .until
            .map(|until| until.saturating_duration_since(Instant::now()));
        if left.is_some_and(|d| d.is_zero()) {
            return false;
        }
        let text = orders::banned_text(left.map(|d| d.as_secs()), &ban.why);
        // The queue is new and empty.
        let _ = outbound.try_send(orders::put_off_messages(text).into());
        true
    }

    /// The tick a sign-in's mute ends on, as this run of the server last knew it.
    fn muted_until(&self, key: &str, seat: Seat) -> Option<u64> {
        match self.muted.get(key) {
            Some(&until) => until,
            None => seat
                .mute_ticks
                .map(|ticks| self.world.tick_count().saturating_add(ticks)),
        }
    }

    /// Note what a sign-in still on its way will have to be told, then give it to the world.
    fn take_order(&mut self, order: Order) {
        match &order {
            Order::Ban { whom, seconds, why } => {
                let until =
                    seconds.and_then(|s| Instant::now().checked_add(Duration::from_secs(s)));
                let why = why.clone();
                self.banned.insert(whom.clone(), Banned { until, why });
            }
            Order::Unban { whom } => {
                self.banned.remove(whom);
            }
            Order::Mute { whom, seconds, .. } => {
                let until = orders::until_tick(self.world.tick_count(), *seconds);
                self.muted.insert(whom.clone(), Some(until));
            }
            Order::Unmute { whom } => {
                self.muted.insert(whom.clone(), None);
            }
            _ => {}
        }
        self.inputs.push(WorldInput::Order(order));
    }

    /// Stage 1 input: network events join the input queue of the next tick, in arrival order. `::tick` is answered
    /// here, since a held world hears nothing.
    fn drain_events(&mut self) {
        for conn in std::mem::take(&mut self.dropped) {
            self.leaving.push(conn);
            self.inputs.push(WorldInput::Lost(conn));
            self.resume();
            self.speed = 1;
        }
        for _ in 0..MAX_EVENTS_PER_TICK {
            let Ok(event) = self.events.try_recv() else {
                break;
            };
            match event {
                NetEvent::Connected {
                    conn,
                    outbound,
                    mut profile,
                    claim,
                    seat,
                } => {
                    let key = canonical_key(&profile.name);
                    // The claim goes with the event, so the name is free again.
                    if self.refuse_banned(&key, &outbound) {
                        continue;
                    }
                    profile.rank = seat.rank;
                    profile.muted_until = self.muted_until(&key, seat);
                    self.conns.insert(conn, outbound);
                    if let Some(claim) = claim {
                        self.claims.insert(conn, claim);
                    }
                    self.inputs.push(WorldInput::Join(conn, Box::new(profile)));
                }
                NetEvent::Message { conn, mut msg } => {
                    if !self.conns.contains_key(&conn) {
                        continue;
                    }
                    if self.world.is_dev()
                        && let ClientMessage::Say { text } = &mut msg
                        && text.starts_with("::")
                    {
                        let rest = self.runner_commands(conn, text);
                        if rest.is_empty() {
                            continue;
                        }
                        *text = rest;
                    }
                    self.queue_intent(conn, msg);
                }
                NetEvent::TakeOver {
                    conn,
                    key,
                    outbound,
                    reply,
                    seat,
                } => {
                    if self.refuse_banned(&key, &outbound) {
                        // "Given", so that it reads the reason and does not try to load the character.
                        let _ = reply.send(true);
                        continue;
                    }
                    let muted_until = self.muted_until(&key, seat);
                    self.conns.insert(conn, outbound);
                    self.taking_over.push((conn, reply));
                    let input = WorldInput::TakeOver(conn, key, seat.rank, muted_until);
                    self.inputs.push(input);
                }
                NetEvent::Order(order) => self.take_order(order),
                NetEvent::Disconnected { conn, on_purpose } => {
                    if self.conns.remove(&conn).is_some() {
                        self.leaving.push(conn);
                        self.inputs.push(if on_purpose {
                            WorldInput::Leave(conn)
                        } else {
                            WorldInput::Lost(conn)
                        });
                        self.resume();
                        self.speed = 1;
                    }
                }
                NetEvent::PartySync { conn, members } => {
                    self.inputs.push(WorldInput::PartySync(conn, members));
                }
            }
        }
    }

    /// Answer the commands in a `;` chain that are the loop's own, and return the ones that are the world's.
    fn runner_commands(&mut self, conn: ConnId, text: &str) -> String {
        let mut theirs: Vec<&str> = Vec::new();
        for one in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let mut words = one.split_whitespace();
            match words.next() {
                Some("::tick") => self.tick_command(conn, TickCommand::parse(words)),
                Some("::trace") => self.trace_command(conn, words.next(), words.next()),
                Some("::speed") => self.speed_command(conn, words.next()),
                Some("::reload") if one.ends_with(" maps") => self.reload_maps(conn),
                Some("::reload") if one.ends_with(" data") => self.reload_data(&[conn]),
                _ => theirs.push(one),
            }
        }
        theirs.join(";")
    }

    /// Reread the maps and put them under the running world. Broken ones are reported and change nothing.
    fn reload_maps(&mut self, conn: ConnId) {
        let read = match &self.reloading {
            Some(with) => with.reloader.maps().map(|maps| (maps, &with.entry)),
            None => Err("this server does not reread its files".to_string()),
        };
        let text = match read {
            Ok((maps, entry)) => {
                self.world
                    .apply_maps(maps.collision, maps.scene, maps.settings);
                entry.send_replace(Entry {
                    fingerprint: maps.fingerprint,
                    spawn: self.world.spawn(),
                });
                // The world changed, not through its inputs.
                if let Some(recorder) = &mut self.recorder {
                    recorder.lose_track();
                }
                tracing::info!("maps reloaded");
                "Maps reloaded.".to_string()
            }
            Err(why) => format!("Maps not reloaded: {why}"),
        };
        if let Some(with) = &mut self.reloading {
            with.reloader.note_files();
        }
        if let Some(tx) = self.conns.get(&conn) {
            // A full queue only misses the answer.
            let _ = tx.try_send(vec![ServerMessage::GameMessage {
                text,
                speaker: None,
            }]);
        }
    }

    /// Reread definitions, maps and scripts, and put them under the running world: all of them or none.
    fn reload_data(&mut self, tell: &[ConnId]) {
        let taken = self.take_data();
        let refused = taken.is_err();
        let text = match taken {
            Ok(()) => {
                tracing::info!("data reloaded");
                "Data reloaded.".to_string()
            }
            Err(why) => format!("Data not reloaded: {why}"),
        };
        if let Some(with) = &mut self.reloading {
            with.reloader.note_data(refused);
        }
        for tx in tell.iter().filter_map(|conn| self.conns.get(conn)) {
            // A full queue only misses the answer.
            let _ = tx.try_send(vec![ServerMessage::GameMessage {
                text: text.clone(),
                speaker: None,
            }]);
        }
    }

    fn take_data(&mut self) -> Result<(), String> {
        let Some(with) = &mut self.reloading else {
            return Err("this server does not reread its files".into());
        };
        let read = with.reloader.everything()?;
        if let Some(why) = self.world.refuses_content(&read.maps.scene) {
            return Err(format!("{why}, which needs the game started again"));
        }
        self.world
            .apply_content(read.maps.collision, read.maps.scene, read.maps.settings);
        self.world.set_scripts(read.scripts);
        with.reloader.take(read.content, read.seen);
        with.entry.send_replace(Entry {
            fingerprint: read.maps.fingerprint,
            spawn: self.world.spawn(),
        });
        // The world changed, not through its inputs.
        if let Some(recorder) = &mut self.recorder {
            recorder.lose_track();
        }
        Ok(())
    }

    fn speed_command(&mut self, conn: ConnId, word: Option<&str>) {
        let text = match word.map(str::parse::<u32>) {
            Some(Ok(n)) if (1..=MOST_SPEED).contains(&n) => {
                self.speed = n;
                format!("The game runs at {n}x.")
            }
            _ => format!("Usage: ::speed <1-{MOST_SPEED}>"),
        };
        if let Some(tx) = self.conns.get(&conn) {
            // A full queue only misses the answer.
            let _ = tx.try_send(vec![ServerMessage::GameMessage {
                text,
                speaker: None,
            }]);
        }
    }

    /// A tick takes only so many intents from one connection. While held, the oldest make way for new ones, so that
    /// the last click is the one that counts.
    fn queue_intent(&mut self, conn: ConnId, msg: ClientMessage) {
        if self.paused {
            let theirs = |i: &WorldInput| matches!(i, WorldInput::Intent(c, _) if *c == conn);
            if self.inputs.iter().filter(|i| theirs(i)).count() >= self.world.intent_cap()
                && let Some(oldest) = self.inputs.iter().position(theirs)
            {
                self.inputs.remove(oldest);
            }
        }
        self.inputs.push(WorldInput::Intent(conn, msg));
    }

    fn tick_command(&mut self, conn: ConnId, command: Option<TickCommand>) {
        let at = self.world.tick_count();
        let text = match command {
            Some(TickCommand::Pause) => {
                self.paused = true;
                self.steps = 0;
                format!("Ticks held after tick {at}.")
            }
            Some(TickCommand::Step(n)) => {
                self.paused = true;
                self.steps = n;
                format!("Running {n} from tick {at}.")
            }
            Some(TickCommand::Resume) => {
                self.resume();
                "Ticks running again.".to_string()
            }
            None => "Usage: ::tick pause | step [ticks] | resume".to_string(),
        };
        if let Some(tx) = self.conns.get(&conn) {
            // A full queue only misses the answer.
            let _ = tx.try_send(vec![ServerMessage::GameMessage {
                text,
                speaker: None,
            }]);
        }
    }

    /// `::trace capture [name]`: write the repro bundle and say where it went.
    fn trace_command(&mut self, conn: ConnId, what: Option<&str>, name: Option<&str>) {
        if what == Some("stages") {
            let lines = self
                .world
                .take_stage_report()
                .unwrap_or_else(|| vec!["No tick has run since the last report.".to_string()]);
            if let Some(tx) = self.conns.get(&conn) {
                for text in lines {
                    let _ = tx.try_send(vec![ServerMessage::GameMessage {
                        text,
                        speaker: None,
                    }]);
                }
            }
            return;
        }
        let text = match (what, &self.recorder) {
            (Some("capture"), Some(recorder)) => {
                let bundle = recorder.bundle(&self.world);
                let name = name.map_or_else(
                    || format!("capture-{}", bundle.ticks),
                    crate::repro::safe_name,
                );
                let path = std::path::Path::new("repro").join(format!("{name}.json"));
                let written = std::fs::create_dir_all("repro")
                    .and_then(|()| std::fs::write(&path, serde_json::to_vec(&bundle)?.as_slice()));
                match written {
                    Ok(()) => format!(
                        "Saved {} ({} ticks, {} inputs{}). Replay: studio replay \"{0}\"",
                        std::path::absolute(&path)
                            .unwrap_or_else(|_| path.clone())
                            .display(),
                        bundle.ticks,
                        bundle.inputs.len(),
                        if bundle.complete { "" } else { ", incomplete" }
                    ),
                    Err(e) => format!("Could not save {}: {e}", path.display()),
                }
            }
            _ => "Usage: ::trace capture [name] | stages".to_string(),
        };
        if let Some(tx) = self.conns.get(&conn) {
            let _ = tx.try_send(vec![ServerMessage::GameMessage {
                text,
                speaker: None,
            }]);
        }
    }

    /// Also when anyone leaves: nobody should come back to a world that is standing still.
    fn resume(&mut self) {
        self.paused = false;
        self.steps = 0;
    }

    /// Send each connection its messages, in order, with one `try_send`. A full or closed queue drops the connection:
    /// removing the sender closes the writer task's channel, which closes the socket.
    fn route(&mut self, outbound: Vec<Outbound>) {
        // Ordered, so that who is dropped first does not depend on hashing.
        let mut parcels: BTreeMap<ConnId, Vec<ServerMessage>> = BTreeMap::new();
        for Outbound { conn, msg } in outbound {
            parcels.entry(conn).or_default().push(msg);
        }
        for (conn, parcel) in parcels {
            let Some(tx) = self.conns.get(&conn) else {
                continue;
            };
            if let Err(e) = tx.try_send(parcel) {
                tracing::warn!(?conn, reason = %e, "dropping connection: outbound queue unusable");
                self.conns.remove(&conn);
                self.dropped.push(conn);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldConfig;
    use crate::world::demo::open_map;
    use shared::coords::TileCoord;
    use std::io;
    use std::sync::Mutex;
    use tracing_subscriber::fmt::MakeWriter;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    /// What a connection was sent, a message at a time.
    struct Heard {
        parcels: mpsc::Receiver<Vec<ServerMessage>>,
        waiting: std::collections::VecDeque<ServerMessage>,
    }

    impl Heard {
        fn new(parcels: mpsc::Receiver<Vec<ServerMessage>>) -> Heard {
            Heard {
                parcels,
                waiting: std::collections::VecDeque::new(),
            }
        }

        fn try_recv(&mut self) -> Result<ServerMessage, mpsc::error::TryRecvError> {
            if self.waiting.is_empty() {
                self.waiting = self.parcels.try_recv()?.into();
            }
            self.waiting
                .pop_front()
                .ok_or(mpsc::error::TryRecvError::Empty)
        }
    }

    fn loop_state(world: World, reloading: Option<Reloading>) -> LoopState {
        LoopState {
            world,
            events: mpsc::channel(1).1,
            interval: MS(100),
            budget: TickBudget::default(),
            stop_rx: std_mpsc::channel().1,
            ticks: Arc::default(),
            players: Arc::default(),
            conns: HashMap::new(),
            dropped: Vec::new(),
            persist: None,
            claims: HashMap::new(),
            leaving: Vec::new(),
            taking_over: Vec::new(),
            desk: None,
            banned: BTreeMap::new(),
            muted: BTreeMap::new(),
            stats: None,
            reloading,
            recorder: None,
            inputs: Vec::new(),
            paused: false,
            steps: 0,
            speed: 1,
        }
    }

    fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_folder(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    #[test]
    fn reload_data_takes_up_new_things_and_changes_nothing_when_something_is_wrong() {
        use shared::data_edit::{DataDocument, InlineTable, Step};
        let dir = tempfile::tempdir().unwrap();
        let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        copy_folder(&shipped, dir.path());
        let content = shared::content::Content::load(dir.path()).unwrap();
        let world = crate::setup::build_world(dir.path(), 1, true).unwrap();
        let entry = watch::Sender::new(Entry {
            fingerprint: 0,
            spawn: world.spawn(),
        });
        let reloader = Reloader::new(dir.path(), content);
        let mut state = loop_state(world, Some(Reloading { reloader, entry }));
        let conn = ConnId(1);
        let (tx, rx) = mpsc::channel(8);
        let mut rx = Heard::new(rx);
        state.conns.insert(conn, tx);
        let mut answer = |state: &mut LoopState| {
            assert_eq!(state.runner_commands(conn, "::reload data"), "");
            match rx.try_recv().unwrap() {
                ServerMessage::GameMessage { text, .. } => text,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(answer(&mut state), "Data reloaded.");
        let revision = state.world.script_revision();

        let mut doc = DataDocument::open(dir.path()).unwrap();
        // One that does not stack: that is changed below.
        let like = "item.scrap_steel";
        let file = doc.file_of(like).unwrap().to_string();
        doc.create("item.fresh_thing", &file, Some(like), &InlineTable::new())
            .unwrap();
        assert!(doc.save().ok);
        assert_eq!(answer(&mut state), "Data reloaded.");
        assert_eq!(state.world.script_revision(), revision + 1);

        // A script that no longer loads stops all of it, so the world never runs half of an edit.
        let script = dir.path().join("scripts/server/broken.luau");
        std::fs::write(&script, "on_npc(").unwrap();
        let why = answer(&mut state);
        assert!(why.starts_with("Data not reloaded: "), "{why}");
        assert!(why.contains("broken"), "{why}");
        assert_eq!(state.world.script_revision(), revision + 1);
        std::fs::remove_file(&script).unwrap();

        doc.set(
            "item.fresh_thing",
            &[Step::Field("stackable".into())],
            Some(&true.into()),
            false,
        )
        .unwrap();
        assert!(doc.save().ok);
        let why = answer(&mut state);
        assert!(
            why.contains("item.fresh_thing stacks or is worn differently"),
            "{why}"
        );
    }

    #[test]
    fn files_edited_outside_the_game_are_taken_up_once_they_settle() {
        let dir = tempfile::tempdir().unwrap();
        let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        copy_folder(&shipped, dir.path());
        let content = shared::content::Content::load(dir.path()).unwrap();
        let world = crate::setup::build_world(dir.path(), 1, true).unwrap();
        let entry = watch::Sender::new(Entry {
            fingerprint: 0,
            spawn: world.spawn(),
        });
        let reloader = Reloader::new(dir.path(), content);
        let mut state = loop_state(world, Some(Reloading { reloader, entry }));
        let (tx, rx) = mpsc::channel(8);
        let mut rx = Heard::new(rx);
        state.conns.insert(ConnId(1), tx);
        let mut looks = |state: &mut LoopState, times: u64| {
            for _ in 0..times * RELOAD_EVERY {
                state.reload_scripts();
                state.reload_files();
                state.world.tick(Vec::new());
            }
            let mut told = Vec::new();
            while let Ok(ServerMessage::GameMessage { text, .. }) = rx.try_recv() {
                told.push(text);
            }
            told
        };
        assert!(looks(&mut state, 3).is_empty(), "nothing changed");
        let file = dir.path().join("data/shops.toml");
        let good = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, format!("{good}\n# a note\n")).unwrap();
        assert!(
            looks(&mut state, 1).is_empty(),
            "it may still be written to"
        );
        assert_eq!(looks(&mut state, 3), ["Data reloaded."], "once");
        std::fs::write(&file, good.replace("item.rag", "item.rga")).unwrap();
        let told = looks(&mut state, 5);
        assert_eq!(told.len(), 1, "said once: {told:?}");
        assert!(told[0].contains("data/shops.toml:"), "{told:?}");
        assert!(told[0].contains("did you mean item.rag?"), "{told:?}");
        std::fs::write(&file, &good).unwrap();
        assert_eq!(looks(&mut state, 3), ["Data reloaded."]);
        // A script that names something new, with a slip in it: one message, and mending the script alone is enough.
        let script = dir.path().join("scripts/server/new.luau");
        let rag = "\n[item.new_rag]\nname = \"New rag\"\nexamine = \"Rag.\"\nmodel = \"neon/items/plank.glb\"\n";
        std::fs::write(dir.path().join("data/items/new.toml"), rag).unwrap();
        let lock = std::fs::read_to_string(dir.path().join("ids.lock")).unwrap();
        let next = lock.split("\nitem = ").nth(1).unwrap().lines().next();
        let next: u32 = next.unwrap().parse().unwrap();
        let lock = lock
            .replace(
                &format!("\nitem = {next}\n"),
                &format!("\nitem = {}\n", next + 1),
            )
            .replace("\n[item]\n", &format!("\n[item]\nnew_rag = {next}\n"));
        std::fs::write(dir.path().join("ids.lock"), lock).unwrap();
        let body = |call: &str| {
            format!("local rag = \"item.new_rag\"\nlocal function f() {call}(rag) end\nreturn f\n")
        };
        std::fs::write(&script, body("sya")).unwrap();
        let told = looks(&mut state, 4);
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].contains("new.luau:2: there is no sya"), "{told:?}");
        std::fs::write(&script, body("say")).unwrap();
        assert_eq!(looks(&mut state, 4), ["Data reloaded."]);
    }

    #[test]
    fn reload_maps_takes_the_files_as_they_are_and_refuses_broken_ones() {
        let dir = tempfile::tempdir().unwrap();
        let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        copy_folder(&shipped, dir.path());
        let content = shared::content::Content::load(dir.path()).unwrap();
        let world = crate::setup::build_world(dir.path(), 1, true).unwrap();
        let entry = watch::Sender::new(Entry {
            fingerprint: 0,
            spawn: world.spawn(),
        });
        let told = entry.subscribe();
        let reloader = Reloader::new(dir.path(), content);
        let mut state = loop_state(world, Some(Reloading { reloader, entry }));
        let conn = ConnId(1);
        let (tx, rx) = mpsc::channel(8);
        let mut rx = Heard::new(rx);
        state.conns.insert(conn, tx);
        let mut answer = |state: &mut LoopState| {
            assert_eq!(state.runner_commands(conn, "::reload maps"), "");
            match rx.try_recv().unwrap() {
                ServerMessage::GameMessage { text, .. } => text,
                other => panic!("{other:?}"),
            }
        };

        let before = state.world.digest();
        assert_eq!(answer(&mut state), "Maps reloaded.");
        assert_eq!(state.world.digest(), before, "the same maps change nothing");
        let first = told.borrow().fingerprint;
        assert_ne!(first, 0);

        let spawn = state.world.spawn();
        let (sx, sy) = spawn.map_square();
        let file = dir.path().join(format!("maps/{sx}_{sy}.toml"));
        let good = std::fs::read_to_string(&file).unwrap();
        let line = good.lines().find(|l| l.starts_with("spawn = ")).unwrap();
        let moved = format!(
            "spawn = {{ x = {}, y = {} }}",
            spawn.x.rem_euclid(64) + 1,
            spawn.y.rem_euclid(64)
        );
        std::fs::write(&file, good.replace(line, &moved)).unwrap();
        assert_eq!(answer(&mut state), "Maps reloaded.");
        assert_eq!(
            told.borrow().spawn.x,
            spawn.x + 1,
            "new characters start there"
        );
        assert_eq!(state.world.spawn(), told.borrow().spawn);

        std::fs::write(&file, good.replace(line, "spawn = nowhere")).unwrap();
        let refused = answer(&mut state);
        assert!(refused.starts_with("Maps not reloaded: "), "{refused}");
        assert_eq!(state.world.spawn().x, spawn.x + 1, "nothing changed");
        // Plain `::reload` is still the world's.
        assert_eq!(state.runner_commands(conn, "::reload"), "::reload");
    }

    #[test]
    fn speed_shortens_the_wait_between_ticks_and_a_chain_is_split() {
        let cfg = WorldConfig {
            dev: true,
            ..WorldConfig::default()
        };
        let mut state = loop_state(World::new(cfg, open_map()), None);
        let conn = ConnId(1);
        let rest = state.runner_commands(conn, "::item scrip 5; ::speed 10;::god");
        assert_eq!(rest, "::item scrip 5;::god");
        assert_eq!(state.speed, 10);
        for bad in ["::speed", "::speed 0", "::speed 21", "::speed fast"] {
            assert_eq!(state.runner_commands(conn, bad), "");
            assert_eq!(state.speed, 10, "{bad}");
        }
        state.dropped.push(conn);
        state.drain_events();
        assert_eq!(state.speed, 1, "back to normal once they leave");
    }

    #[test]
    fn classify_boundaries() {
        let b = TickBudget::default();
        assert_eq!(b.classify(MS(49)), BudgetStatus::Ok);
        assert_eq!(b.classify(MS(50)), BudgetStatus::Ok);
        assert_eq!(
            b.classify(MS(50) + Duration::from_micros(1)),
            BudgetStatus::OverSoft
        );
        assert_eq!(b.classify(MS(100)), BudgetStatus::OverSoft);
        assert_eq!(
            b.classify(MS(100) + Duration::from_micros(1)),
            BudgetStatus::OverHard
        );
    }

    #[test]
    fn schedule_keeps_cadence_when_on_time() {
        let t0 = Instant::now();
        let mut s = Schedule::new(MS(600), t0);
        assert_eq!(s.due(), t0);
        assert_eq!(s.finish_tick(t0 + MS(20)), None);
        assert_eq!(s.due(), t0 + MS(600));
        assert_eq!(s.finish_tick(t0 + MS(600) + MS(30)), None);
        assert_eq!(
            s.due(),
            t0 + MS(1200),
            "no drift: slots are multiples of the interval"
        );
    }

    #[test]
    fn slow_tick_resets_schedule_without_burst() {
        let t0 = Instant::now();
        let mut s = Schedule::new(MS(600), t0);
        // The tick due at t0 finishes 1800 ms later: 3 slots were missed.
        let late = s.finish_tick(t0 + MS(1800)).expect("overrun detected");
        assert_eq!(late, MS(1200));
        assert_eq!(
            s.due(),
            t0 + MS(1800),
            "next tick starts now, not at the missed t0+600"
        );
        // And the cadence resumes from there: exactly one tick per slot, no catch-up.
        assert_eq!(s.finish_tick(t0 + MS(1800) + MS(10)), None);
        assert_eq!(s.due(), t0 + MS(2400));
    }

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Capture {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for Capture {
        type Writer = Capture;
        fn make_writer(&'a self) -> Capture {
            self.clone()
        }
    }

    fn logged(report: TickReport) -> String {
        let cap = Capture::default();
        let sub = tracing_subscriber::fmt()
            .with_writer(cap.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::DEBUG)
            .finish();
        tracing::subscriber::with_default(sub, || report_tick(&report, &TickBudget::default()));
        String::from_utf8(cap.0.lock().unwrap().clone()).unwrap()
    }

    fn report(total: Duration) -> TickReport {
        TickReport {
            tick: 42,
            players: 3,
            drain: Duration::ZERO,
            world: total,
            route: Duration::ZERO,
            total,
        }
    }

    #[test]
    fn fast_tick_logs_debug_only() {
        let log = logged(report(MS(5)));
        assert!(log.contains("DEBUG") && log.contains("tick=42"), "{log}");
        assert!(!log.contains("WARN") && !log.contains("ERROR"), "{log}");
    }

    #[test]
    fn overrun_logs_warn_with_tick_number() {
        let log = logged(report(MS(80)));
        assert!(
            log.contains("WARN") && log.contains("tick=42") && log.contains("soft budget"),
            "{log}"
        );
    }

    #[test]
    fn hard_overrun_logs_error() {
        let log = logged(report(MS(700)));
        assert!(
            log.contains("ERROR") && log.contains("hard budget"),
            "{log}"
        );
    }

    // ---- runner tests: real thread, 5 ms interval, generous timeouts, no exact-time assertions ----

    struct Rig {
        events: mpsc::Sender<NetEvent>,
        handle: TickHandle,
    }

    fn rig() -> Rig {
        let (events, rx) = mpsc::channel(256);
        let world = World::new(WorldConfig::default(), open_map());
        let handle = TickRunner::spawn(world, rx, MS(5), TickBudget::default(), None);
        Rig { events, handle }
    }

    fn eventually(what: &str, mut cond: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if cond() {
                return;
            }
            std::thread::sleep(MS(2));
        }
        panic!("timed out waiting for: {what}");
    }

    fn connect(rig: &Rig, id: u64, capacity: usize) -> (ConnId, Heard) {
        let (tx, rx) = mpsc::channel(capacity);
        let conn = ConnId(id);
        rig.events
            .blocking_send(NetEvent::Connected {
                conn,
                outbound: tx,
                profile: PlayerProfile::guest(conn, TileCoord::new(32, 32, 0)),
                claim: None,
                seat: Seat::default(),
            })
            .unwrap();
        (conn, Heard::new(rx))
    }

    #[test]
    fn runner_ticks_at_interval() {
        let r = rig();
        eventually("20 ticks", || r.handle.ticks_completed() >= 20);
        r.handle.shutdown();
    }

    #[test]
    fn runner_routes_events_in_and_messages_out() {
        let r = rig();
        let (conn, mut rx) = connect(&r, 1, 64);
        eventually("welcome", || {
            matches!(
                rx.try_recv(),
                Ok(ServerMessage::Welcome { player_id: 1, .. })
            )
        });
        r.events
            .blocking_send(NetEvent::Message {
                conn,
                msg: ClientMessage::WalkTo {
                    x: 34,
                    y: 32,
                    run: false,
                },
            })
            .unwrap();
        let mut steps = 0;
        eventually("two steps of sync", || {
            while let Ok(m) = rx.try_recv() {
                if let ServerMessage::Sync { moves, .. } = m {
                    steps += moves.iter().map(|m| m.steps.len()).sum::<usize>();
                }
            }
            steps >= 2
        });
        assert_eq!(steps, 2);
        r.handle.shutdown();
    }

    #[test]
    fn disconnect_event_removes_player() {
        let r = rig();
        let (conn, _rx) = connect(&r, 1, 64);
        eventually("player joined", || r.handle.player_count() == 1);
        r.events
            .blocking_send(NetEvent::Disconnected {
                conn,
                on_purpose: false,
            })
            .unwrap();
        eventually("player left", || r.handle.player_count() == 0);
        r.handle.shutdown();
    }

    #[test]
    fn unusable_outbound_queue_drops_connection_but_ticking_continues() {
        let r = rig();
        // Room for what joining says and nothing more: the first step taken does not fit.
        let (conn, mut rx) = connect(&r, 1, 1);
        send(&r, conn, walk(40));
        let joined_at = r.handle.ticks_completed();
        eventually("join handled", || {
            r.handle.ticks_completed() > joined_at + 3
        });
        eventually(
            "the connection was dropped, which removes the player",
            || r.handle.player_count() == 0,
        );
        assert!(matches!(rx.try_recv(), Ok(ServerMessage::Welcome { .. })));
        while rx.try_recv().is_ok() {}
        assert!(
            matches!(rx.try_recv(), Err(mpsc::error::TryRecvError::Disconnected)),
            "the runner closed the queue"
        );
        let before = r.handle.ticks_completed();
        eventually("still ticking", || r.handle.ticks_completed() > before + 5);
        r.handle.shutdown();
    }

    #[test]
    fn shutdown_joins_and_notifies() {
        let r = rig();
        let (_conn, mut rx) = connect(&r, 1, 64);
        eventually("joined", || r.handle.player_count() == 1);
        r.handle.shutdown();
        let mut saw = false;
        while let Ok(m) = rx.try_recv() {
            saw |= matches!(
                m,
                ServerMessage::Disconnect {
                    reason: DisconnectReason::ServerShutdown
                }
            );
        }
        assert!(saw, "connection was told about the shutdown");
    }

    #[test]
    fn tick_stats_report_the_average_and_worst_once_a_second() {
        let mut stats = TickStats::default();
        let us = Duration::from_micros;
        for n in 1..STATS_TICKS {
            assert_eq!(stats.record(us(100)), None, "tick {n}");
        }
        let expected = ServerMessage::DevStats {
            tick_avg_us: 190,
            tick_max_us: 1000,
        };
        assert_eq!(stats.record(us(1000)), Some(expected));
        // It starts over, so one slow tick does not stay the worst for ever.
        for _ in 1..STATS_TICKS {
            assert_eq!(stats.record(us(50)), None);
        }
        let fresh = ServerMessage::DevStats {
            tick_avg_us: 50,
            tick_max_us: 50,
        };
        assert_eq!(stats.record(us(50)), Some(fresh));
    }

    fn stats_seen(dev: bool) -> bool {
        let (events, rx) = mpsc::channel(256);
        let config = WorldConfig {
            dev,
            ..WorldConfig::default()
        };
        let world = World::new(config, open_map());
        let handle = TickRunner::spawn(world, rx, MS(5), TickBudget::default(), None);
        let r = Rig { events, handle };
        let (_conn, mut out) = connect(&r, 1, 1024);
        eventually("enough ticks", || {
            r.handle.ticks_completed() > u64::from(STATS_TICKS) * 3
        });
        r.handle.shutdown();
        std::iter::from_fn(|| out.try_recv().ok())
            .any(|m| matches!(m, ServerMessage::DevStats { .. }))
    }

    #[test]
    fn only_a_dev_server_sends_tick_stats() {
        assert!(stats_seen(true));
        assert!(!stats_seen(false));
    }

    #[test]
    fn messages_from_unknown_connections_are_ignored() {
        let r = rig();
        r.events
            .blocking_send(NetEvent::Message {
                conn: ConnId(77),
                msg: ClientMessage::WalkTo {
                    x: 1,
                    y: 1,
                    run: false,
                },
            })
            .unwrap();
        eventually("some ticks", || r.handle.ticks_completed() >= 5);
        assert_eq!(r.handle.player_count(), 0);
        r.handle.shutdown();
    }

    // ---- `::tick` ----

    fn dev_rig() -> Rig {
        let (events, rx) = mpsc::channel(256);
        let config = WorldConfig {
            dev: true,
            ..WorldConfig::default()
        };
        let world = World::new(config, open_map());
        let handle = TickRunner::spawn(world, rx, MS(2), TickBudget::default(), None);
        Rig { events, handle }
    }

    fn send(r: &Rig, conn: ConnId, msg: ClientMessage) {
        r.events
            .blocking_send(NetEvent::Message { conn, msg })
            .unwrap();
    }

    fn command(r: &Rig, conn: ConnId, text: &str) {
        send(r, conn, ClientMessage::Say { text: text.into() });
    }

    fn walk(x: i32) -> ClientMessage {
        ClientMessage::WalkTo {
            x,
            y: 32,
            run: false,
        }
    }

    /// Ticks completed once the count has stopped moving.
    fn settled(r: &Rig) -> u64 {
        let mut last = r.handle.ticks_completed();
        eventually("the ticks to stop", || {
            std::thread::sleep(MS(40));
            let now = r.handle.ticks_completed();
            std::mem::replace(&mut last, now) == now
        });
        last
    }

    #[test]
    fn trace_capture_saves_a_bundle_that_replays() {
        let r = dev_rig();
        let (conn, mut rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        send(&r, conn, walk(40));
        command(&r, conn, "::trace capture runner_capture_test");
        let mut said = String::new();
        eventually("the answer", || {
            while let Ok(msg) = rx.try_recv() {
                if let ServerMessage::GameMessage { text, .. } = msg
                    && text.starts_with("Saved")
                {
                    said = text;
                }
            }
            !said.is_empty()
        });
        r.handle.shutdown();
        let path = std::path::Path::new("repro/runner_capture_test.json");
        let bundle: crate::repro::Bundle =
            serde_json::from_slice(&std::fs::read(path).expect("it was written")).expect("parses");
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir("repro");
        assert!(said.contains("runner_capture_test.json"), "{said}");
        assert!(bundle.complete && bundle.dev);
        let world = World::new(
            WorldConfig {
                dev: true,
                seed: bundle.seed,
                ..WorldConfig::default()
            },
            open_map(),
        );
        assert_eq!(crate::repro::replay(&bundle, world), Ok(bundle.digest));
    }

    #[test]
    fn trace_stages_says_where_the_time_went() {
        let r = dev_rig();
        let (conn, mut rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        eventually("some ticks", || r.handle.ticks_completed() >= 3);
        command(&r, conn, "::trace stages");
        let mut lines = Vec::new();
        eventually("the report", || {
            while let Ok(msg) = rx.try_recv() {
                if let ServerMessage::GameMessage { text, .. } = msg {
                    lines.push(text);
                }
            }
            lines.iter().any(|l| l.starts_with("views"))
        });
        r.handle.shutdown();
        assert!(
            lines.iter().any(|l| l.contains("ticks, microseconds")),
            "{lines:?}"
        );
        assert!(lines.iter().any(|l| l.starts_with("combat")), "{lines:?}");
    }

    #[test]
    fn a_paused_loop_runs_only_the_ticks_it_is_stepped() {
        let r = dev_rig();
        let (conn, _rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        command(&r, conn, "::tick pause");
        let held = settled(&r);
        command(&r, conn, "::tick step 7");
        assert_eq!(settled(&r), held + 7);
        command(&r, conn, "::tick step");
        assert_eq!(settled(&r), held + 8);
        command(&r, conn, "::tick resume");
        eventually("ticking again", || r.handle.ticks_completed() > held + 30);
        r.handle.shutdown();
    }

    #[test]
    fn what_is_sent_while_paused_waits_for_the_next_tick_and_the_newest_is_kept() {
        let r = dev_rig();
        let (conn, mut rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        command(&r, conn, "::tick pause");
        settled(&r);
        while rx.try_recv().is_ok() {}
        // More than a tick takes from one player: the last click must not be the one thrown away.
        for x in [20, 21, 22, 23, 24, 25, 34] {
            send(&r, conn, walk(x));
        }
        settled(&r);
        let moved = |rx: &mut Heard| {
            std::iter::from_fn(|| rx.try_recv().ok())
                .filter_map(|m| match m {
                    ServerMessage::Sync { moves, .. } => Some(moves),
                    _ => None,
                })
                .flatten()
                .flat_map(|m| m.steps)
                .collect::<Vec<_>>()
        };
        assert!(moved(&mut rx).is_empty(), "nothing moves while held");
        command(&r, conn, "::tick step");
        settled(&r);
        assert_eq!(moved(&mut rx), vec![TileCoord::new(33, 32, 0)]);
        r.handle.shutdown();
    }

    #[test]
    fn leaving_ends_a_pause() {
        let r = dev_rig();
        let (conn, _rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        command(&r, conn, "::tick pause");
        settled(&r);
        r.events
            .blocking_send(NetEvent::Disconnected {
                conn,
                on_purpose: false,
            })
            .unwrap();
        eventually("player left", || r.handle.player_count() == 0);
        r.handle.shutdown();
    }

    #[test]
    fn only_a_dev_server_pauses() {
        let r = rig();
        let (conn, _rx) = connect(&r, 1, 1024);
        eventually("joined", || r.handle.player_count() == 1);
        command(&r, conn, "::tick pause");
        let before = r.handle.ticks_completed();
        eventually("still ticking", || r.handle.ticks_completed() > before + 20);
        r.handle.shutdown();
    }
}
