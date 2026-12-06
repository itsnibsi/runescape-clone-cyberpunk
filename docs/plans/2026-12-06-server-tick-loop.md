# Server tick loop and first connection Implementation Plan (M1 step 3)

Status: **approved 2026-12-06**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** A headless server with a deterministic 600 ms world tick, a TCP listener that handshakes clients and
feeds their intents into the tick, and one player entity that walks/runs along `shared::pathfinding` paths.

**Architecture:** The world is a pure, synchronous state machine (`World::tick(inputs) -> outbound`) with no
tokio, no sockets and no wall clock; tests drive it N ticks without sleeping. A dedicated OS thread owns the
`World` and paces it against a fixed schedule. tokio tasks own sockets and talk to the tick thread only through
channels. Movement paths are computed when an intent is processed and consumed one stage later in the same tick.

**Tech Stack:** Rust 2024, tokio 1.54 (adds `sync`, `io-util` features), tracing 0.1, `shared` crate (postcard
protocol, BFS, collision), rand 0.10 (`RngExt`; dev-only in the server for now).

**Spec:** `CLAUDE.md` §2 (server rules, tick loop, networking), §11 (process), §13; `docs/tech/protocol.md`;
`docs/design/pathfinding.md`.

## Global Constraints
- Tick = `TICK_MS` = 600 ms. Walk = 1 tile/tick, run = 2 tiles/tick (`shared::pathfinding::advance`).
- Stage order (CLAUDE.md §2): input queue → scripts/timers → movement → combat → NPC AI → world updates →
  persistence flush scheduling → outbound sync. Unbuilt stages are documented, not stubbed in code.
- Server is authoritative: the client sends intents only; never trust client positions or timing.
- Game time is integer ticks. The wall clock is allowed only for pacing the loop, handshake timeouts and
  timing diagnostics, never in `World` state or logic.
- Determinism: no RNG yet (one seedable RNG per world arrives with the first dice-rolling system), no `HashMap` iteration in results, ordered containers only.
- Protocol enums are append-only (`docs/tech/protocol.md`); golden bytes pin the encoding.
- "Rustbloom" appears only in `shared/src/branding.rs`.
- Tests first for game logic; Conventional Commits; push after each green step and confirm CI.

## Review Focus
1. Garbage, oversized or truncated frames, or silence, before and after the handshake: close the connection, never
   panic, never hang the tick. (Task 5)
2. `WalkTo` spam (hundreds per tick): bounded work. At most one pathfind per player per tick, last intent wins,
   extra messages beyond a cap are dropped. (Task 3)
3. `WalkTo` to a blocked, unloaded, other-plane or absurd (`i32::MIN/MAX`) target: no panic; walks to the nearest
   reachable tile or stays put. (Task 3)
4. Client disconnects mid-path or mid-tick: player removed next input stage, no sends to a dead channel. (Tasks 3, 5)
5. Slow or stalled reader: outbound queue fills, that connection is dropped; the tick never blocks. (Task 5)
6. A tick that overruns 600 ms: warn, do not burst-catch-up. (Task 4)

## File Structure
```
shared/src/protocol/mod.rs    + ServerMessage::Welcome, ServerMessage::Sync, EntityMove (append-only)
shared/examples/path_bench.rs timing harness for worst-case searches (Task 1)
server/src/lib.rs             + pub mod world, tick, net, harness
server/src/world/mod.rs       World, WorldConfig, WorldInput, Outbound, tick stage order
server/src/world/player.rs    Player, PlayerId, ConnId, movement stage
server/src/tick.rs            TickRunner (pacing thread), TickBudget, per-tick timing + warnings
server/src/net.rs             listener, per-connection task, NetEvent, handshake, channel handoff
server/src/harness.rs         TestWorld: step N ticks, push intents, read outbound, digest
server/src/main.rs            wires config, demo map, runner, listener, shutdown
server/tests/tcp_walk.rs      real-socket integration tests
docs/tech/tick-order.md       stage order + which stages exist
docs/tech/decisions/0004-tick-thread-and-channels.md
```

## Design

**World state.**
```rust
pub struct PlayerId(pub u32);              // allocated from a counter in World, never reused in a session
pub struct ConnId(pub u64);                // allocated by net.rs
pub struct Player { id: PlayerId, conn: ConnId, pos: TileCoord, path: VecDeque<TileCoord>, run: bool }
pub struct World {
    tick: u64, collision: CollisionMap,
    players: BTreeMap<PlayerId, Player>, by_conn: BTreeMap<ConnId, PlayerId>, next_player: u32,
}
pub struct WorldConfig { spawn: TileCoord, max_intents_per_player_per_tick: usize /* 8 */ }
pub enum WorldInput { Join(ConnId), Intent(ConnId, ClientMessage), Leave(ConnId) }
pub struct Outbound { pub conn: ConnId, pub msg: ServerMessage }
impl World {
    pub fn new(cfg: WorldConfig, collision: CollisionMap) -> World;
    pub fn tick(&mut self, inputs: Vec<WorldInput>) -> Vec<Outbound>;   // one full tick, in stage order
    pub fn tick_count(&self) -> u64;
    pub fn player_pos(&self, id: PlayerId) -> Option<TileCoord>;
    pub fn digest(&self) -> u64;   // FNV-1a over tick + ordered player state; no std Hasher (not stable)
}
```
`World::tick` stages today: (1) input queue: apply Join/Leave/Intent in arrival order; a `WalkTo` computes the
path with `find_path` (target plane forced to the player's plane) and replaces `path`; (2) movement: `advance`
consumes 1–2 tiles, pos updates; (3) outbound sync: `Sync { tick, moves }` to each connection with movement this
tick. Scripts, combat, NPC AI, world updates and persistence are documented in `tick-order.md` and absent in
code. No RNG yet: the per-world seeded RNG is added with the first system that rolls dice (decided).

**Protocol additions** (append at the end of the enums; `PROTOCOL_VERSION` stays 1, which the append-only rule
allows):
```rust
ServerMessage::Welcome { player_id: u32, tick: u64, position: TileCoord }
ServerMessage::Sync { tick: u64, moves: Vec<EntityMove> }
pub struct EntityMove { pub id: u32, pub steps: Vec<TileCoord>, pub run: bool }   // 1 or 2 tiles this tick
```
`Pong` stays in the network task (not game state, and not worth a tick of latency).

**Thread and channel design.**
- tokio runtime: accept loop + one task per connection. Each connection task splits the socket: a reader that
  fills `FrameBuffer` and a writer fed by `mpsc::Sender<ServerMessage>` (bounded, 64).
- Handoff in: one `tokio::sync::mpsc::channel::<NetEvent>(4096)` shared by all connection tasks.
  `NetEvent = Connected { conn, outbound } | Message { conn, msg } | Disconnected { conn }`. Reader tasks `await`
  the send (backpressure falls on that one socket, never on the tick). The tick thread drains with `try_recv` at
  the start of each tick. That drained list is the tick's input queue.
- Handoff out: the tick thread holds `HashMap<ConnId, Sender<ServerMessage>>` (lookup only, never iterated for
  logic) and routes `Outbound` with `try_send`. A full queue or closed channel drops the connection.
- Handshake runs in the connection task before `Connected` is emitted, via `negotiate`. Nothing but an accepted
  `Hello` is allowed first, with a 5 s handshake timeout. Intents are `Message` events; `Ping` is answered locally.
- Tick thread = plain `std::thread`, schedule `next += 600 ms` against `Instant`, `sleep_until`. If a tick
  finishes after its deadline, log `warn!` and reset the schedule to now (no burst). `TickRunner` takes a
  `tick_interval: Duration` so integration tests can run at 5 ms; production uses `TICK_MS`.

**Timing and budget.** `TickBudget { soft: 50 ms, hard: 600 ms }`; `classify(Duration) -> Ok | OverSoft | OverHard`.
Every tick emits a `tracing` span with `tick` and per-stage `elapsed_us`; `debug!` normally, `warn!` over soft,
`error!` over hard.

**Demo map.** Until the map exporter exists, `main.rs` builds a flat 3×3 map-square world around spawn
`(32, 32, 0)` with a few walls, in `server/src/world/demo.rs`. Replaced by exported data later.

## Tasks

### Task 1: Pathfinding benchmark, then decide on optimisation
**Files:** Create `shared/examples/path_bench.rs`; modify `shared/src/collision.rs` or `pathfinding.rs` only if
the rule below triggers; modify `docs/backlog.md`, `docs/design/pathfinding.md`.
**Produces:** measured numbers in `docs/design/pathfinding.md`.
- [ ] **Step 1:** Write `path_bench` (std `Instant`, no new deps): 3×3 open squares, searches (a) target 60 tiles
  away, (b) unreachable target in a sealed 3×3 pocket far from the start (explores the full window), (c) fully
  open ground with the target outside the 128 window. 1000 iterations each, print min/median/max µs.
- [ ] **Step 2:** Run `cargo run --release -p shared --example path_bench`; record results.
- [ ] **Step 3 (decision rule):** if worst-case median is > **0.5 ms**, optimise: have `find_path` copy the
  128×128 window's flags once into a local array (one `HashMap` lookup per map square, not per neighbour probe);
  keep the public API and all 51 tests unchanged. A `CollisionMap::get` cache is **not** used, because `get(&self)`
  would need interior mutability and would make the map `!Sync`. If ≤ 0.5 ms, record the numbers and close the
  backlog item without code changes. Budget reasoning: one search per player per tick is enforced in Task 3, so
  50 players at 0.5 ms fit the 50 ms soft budget.
- [ ] **Step 4:** `cargo test -p shared` still 51 passing; re-run the bench to show before/after.
- [ ] **Step 5:** Commit `perf(shared): …` (or `docs: pathfinding benchmark results` if no code change). Push, CI.

### Task 2: Protocol additions
**Files:** Modify `shared/src/protocol/mod.rs`, `shared/src/protocol/codec.rs` (tests), `docs/tech/protocol.md`.
**Produces:** `ServerMessage::{Welcome, Sync}`, `EntityMove` as above.
- [ ] **Step 1:** Failing tests: round trip of `Welcome` and `Sync` (with 0, 1 and 2-step moves); golden bytes
  for `Welcome { player_id: 1, tick: 7, position: (32,32,0) }`; **the existing golden bytes for the old
  variants are unchanged** (proves append-only).
- [ ] **Step 2:** Run, see failures. **Step 3:** append the variants and `EntityMove` (derive
  `Clone, Debug, PartialEq, Eq, Serialize, Deserialize`). **Step 4:** run `cargo test -p shared`.
- [ ] **Step 5:** Update `protocol.md` message list. Commit `feat(shared): welcome and sync messages`.

### Task 3: World core and test harness (no IO)
**Files:** Create `server/src/world/{mod,player,demo}.rs`, `server/src/harness.rs`, `docs/tech/tick-order.md`;
modify `server/src/lib.rs`, `server/Cargo.toml` (`rand`, `thiserror` if needed).
**Interfaces:** consumes `shared::pathfinding::{find_path, advance}`, `CollisionMap`, `ClientMessage`; produces
`World`, `WorldInput`, `Outbound` (see Design) and
`TestWorld { fn new() -> Self; fn join(&mut self) -> ConnId; fn send(&mut self, ConnId, ClientMessage);
fn leave(&mut self, ConnId); fn step(&mut self, n: u32) -> Vec<Outbound>; fn pos(&self, ConnId) -> TileCoord;
fn digest(&self) -> u64 }`. `TestWorld` queues inputs and feeds them to the next `step`.
- [ ] **Step 1: failing tests** (`server/src/world/mod.rs` `#[cfg(test)]`, using `TestWorld` on an open map):
  - `join_sends_welcome_at_spawn`
  - `walk_moves_one_tile_per_tick`: `WalkTo` 9 tiles east, after 1 tick the player is 1 tile along; 9 ticks to
    arrive; one `Sync` per tick with 1-step moves; no sync once idle.
  - `run_moves_two_tiles_per_tick`: 9-tile path takes 5 ticks, last tick has a 1-step move.
  - `intent_is_processed_the_tick_it_arrives` (first step happens in the same `step`).
  - `new_walkto_replaces_path_mid_walk`; `last_walkto_wins_within_one_tick` (3 intents, 1 pathfind result).
  - `intents_over_cap_are_dropped` (cap 8; 100 intents queued; only the first 8 count; world stays consistent).
  - `walk_around_wall` and `walk_to_blocked_tile_stops_adjacent`.
  - `walk_to_extreme_coordinates_does_not_panic` (`i32::MIN`, `i32::MAX`, other plane's coordinates).
  - `walkto_before_join_is_ignored`; `leave_removes_player_and_clears_path`; `leave_mid_path_then_more_ticks`.
  - `same_inputs_same_digest` (two worlds, 200 ticks of scripted intents from a test-local seeded RNG) and
    `different_inputs_different_digest`.
- [ ] **Step 2:** `cargo test -p server world::` and confirm they fail (compile errors count only until stubs exist;
  show assertion failures).
- [ ] **Step 3:** Implement `World`, `Player` and `TestWorld`. The movement stage iterates `BTreeMap` in `PlayerId`
  order. Intent handling: `WalkTo` from a conn with no player is ignored; `Hello`/`Ping` arriving as intents are
  ignored. Add `docs/tech/tick-order.md`.
- [ ] **Step 4:** `cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`.
- [ ] **Step 5:** Commit `feat(server): deterministic world tick with player walking`. Push, CI.

### Task 4: Tick runner, pacing and timing diagnostics
**Files:** Create `server/src/tick.rs`; modify `server/src/lib.rs`.
**Interfaces:** `TickBudget { soft: Duration, hard: Duration }` with `fn classify(&self, Duration) -> BudgetStatus`;
`BudgetStatus { Ok, OverSoft, OverHard }`; `TickRunner::spawn(world: World, rx: mpsc::Receiver<NetEvent>,
interval: Duration, budget: TickBudget) -> TickHandle`; `TickHandle::shutdown(self)` (joins the thread; sends
`Disconnect { ServerShutdown }` to all conns first). `NetEvent` is defined in this task, in `tick.rs`
(the consumer); `net.rs` in Task 5 imports it.
- [ ] **Step 1: failing tests:** `classify` boundaries (49 ms Ok, 50 ms+1 OverSoft, 600 ms+1 OverHard);
  `runner_ticks_at_interval` (5 ms interval, 20 ticks observed through a test hook within 2 s, not an exact time
  assertion); `slow_tick_resets_schedule_without_burst` (inject a tick that sleeps 3× interval via a test-only
  hook; the next 3 ticks are not run back-to-back, checked by monotonic tick start timestamps being ≥ interval
  apart minus 1 ms jitter); `overrun_logs_warn` (a `fmt` subscriber writing to a shared `Vec<u8>` via a
  `MakeWriter`; assert "WARN" and the tick number appear); `shutdown_joins_and_notifies`.
- [ ] **Step 2:** run, see failures. **Step 3:** implement; input drain is `try_recv` loop, converting
  `NetEvent` into `WorldInput` and managing the `ConnId → Sender` table; a closed/full sender converts into a
  `WorldInput::Leave` on the next tick. **Step 4:** tests, fmt, clippy.
- [ ] **Step 5:** Commit `feat(server): paced tick runner with per-tick timing and overrun warnings`. Push, CI.

### Task 5: TCP listener, handshake, channel handoff, integration tests
**Files:** Create `server/src/net.rs`, `server/tests/tcp_walk.rs`; modify `server/src/main.rs`, `server/src/lib.rs`,
`Cargo.toml` (tokio features `sync`, `io-util`), `docs/tech/protocol.md`,
`docs/tech/decisions/0004-tick-thread-and-channels.md`, `docs/tech/versions.md`, `CLAUDE.md` §12/§13.
**Interfaces:** `pub async fn serve(listener: TcpListener, events: mpsc::Sender<NetEvent>, shutdown:
watch::Receiver<bool>)`; `ServerConfig { port: u16, tick_interval }`, parsed from the CLI: `--port <n>` (default 0 = ephemeral), always bound to
`127.0.0.1`. On start the server prints one stdout line `LISTENING 127.0.0.1:<port>` so the parent (the Godot client)
can read the port. Tests bind port 0 and read the local address.
- [ ] **Step 1: failing integration tests** (real sockets, 5 ms tick):
  - `handshake_then_welcome`: Hello → `HelloReply::Accepted`, then `Welcome` with spawn position.
  - `version_mismatch_is_refused`: `HelloReply::VersionMismatch` then `Disconnect{VersionMismatch}`, socket closed.
  - `walkto_before_hello_closes_connection`.
  - `garbage_bytes_close_connection` and `oversize_length_prefix_closes_connection` (no allocation of 4 GiB; the
    server stays up and a second client still connects).
  - `silent_client_times_out` (handshake timeout configurable to 100 ms in tests).
  - `ping_pong_works` (no tick needed).
  - `walk_over_tcp`: send `WalkTo` 5 tiles east, collect `Sync` messages; sum of steps = 5, `tick` strictly
    increasing, final position matches.
  - `two_clients_are_independent` (two players, each sees its own `Welcome`, distinct `player_id`).
  - `disconnect_mid_walk_does_not_break_server` (drop socket; another client still ticks and walks).
  - `slow_reader_is_dropped_not_blocking` (client never reads; with a 1-slot outbound the connection closes while a
    second client keeps getting syncs at pace).
  - `fragmented_frames`: a `WalkTo` frame written one byte at a time still works.
- [ ] **Step 2:** run, see failures. **Step 3:** implement `serve` and the connection task; wire `main.rs`
  (CLI parse, tracing init, runner, listener, `LISTENING` line, ctrl-c → shutdown); add a test that the line is printed. **Step 4:** full workspace tests, fmt, clippy; manual smoke:
  `cargo run -p server` starts and logs tick timing at `RUST_LOG=debug`.
- [ ] **Step 5:** Docs: ADR 0004; `protocol.md` handshake/timeout notes; CLAUDE.md §12 and §13 (server run
  command, `RUST_LOG`); versions.md notes tokio features. Re-check the Godot 4.8 status on godotengine.org and
  record it (as of the search on 2026-12-06: 4.8 RC 1 shipped, stable not announced; staying on 4.7.2).
- [ ] **Step 6:** Commit `feat(server): tcp listener, handshake and walking over the wire`. Push, confirm CI on all
  three OSes.

## Decisions I'll make (one-liners, CLAUDE.md §11.5)
- World is a pure state machine; the tick thread and sockets are a thin shell around it (tests need no sleeping).
- Dedicated `std::thread` for the tick, not a tokio task, so async work can never delay a tick.
- Inbound: one bounded mpsc; outbound: per-connection bounded mpsc with `try_send` and drop-on-full.
- `Ping` is answered in the network task; the protocol version stays 1 (append-only additions).
- Overrun policy: warn and reset the schedule, no catch-up burst.
- Demo map in code until the map exporter exists.

## Out of scope
Login/accounts and character persistence (next step), interest-management filtering and other-entity visibility
(see question 1), run energy, NPCs, combat, scripts/timers, the client side (client-ext networking), map export,
input record/replay files.

## Parked in `docs/backlog.md`
- `godot --headless --import` segfault on Windows: still parked, not blocking.
- Input record/replay log for the tick (deterministic replay of a whole session).

## Decisions from review (2026-12-06)
1. Interest management deferred to step 4 (with client-side entity rendering); outbound stays per-recipient.
2. No login this step: fixed spawn on handshake; login arrives with persistence.
3. Budget: warn at 50 ms, error at 600 ms.
4. Seeded RNG is added with the first system that needs dice, not before.
5. Port is passed on the CLI (`--port`, default ephemeral); server prints `LISTENING <addr>`.
6. Intent cap: at most 8 client messages per player are handled per tick; extras are dropped (debug log). Tunable
   constant `max_intents_per_player_per_tick`. Pending the user's confirmation after the explanation.
