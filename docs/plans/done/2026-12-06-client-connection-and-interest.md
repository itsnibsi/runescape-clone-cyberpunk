# Client connection, entity rendering and interest management Implementation Plan (M1 step 4)

Status: **complete 2026-12-06** (open questions answered by "go" with the recommended defaults)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Launching the Godot client starts the local server as a child process, connects, and shows you walking
around a flat dev world by clicking, along with every other player within view range, smoothly interpolated between
600 ms ticks.

**Architecture:** Server-side interest management first (per-recipient visibility sets with enter/leave messages),
then a pure-Rust client session in `client-ext` (blocking TCP on a background thread, entity table, interpolation
math) tested end-to-end against the in-process server, then thin gdext glue and a GDScript dev scene on top.

**Tech Stack:** Rust 2024, godot-rust 0.5.6 (`api-4-7`), std TCP threads on the client (no tokio in `client-ext`),
Godot 4.7.2, existing `shared` protocol (postcard 1.x).

**Spec:** `CLAUDE.md` §2 (interest management ~15 tiles, client rules, single-player process model), §5.1 (click
and camera rules), §10 (M1 checklist: launch, local server, movement, interpolation); ADR 0004;
`docs/tech/tick-order.md`; `docs/tech/protocol.md`.

## Global Constraints
- The client is a renderer and input device: it predicts nothing but cosmetics (§2). Positions come from the server.
- Movement interpolates between tick positions; the walk animation or marker may start immediately, the position
  does not.
- Interest radius is a tunable constant (`shared::constants::INTEREST_RADIUS = 15`).
- Protocol enums are append-only; golden bytes pin the encoding; `PROTOCOL_VERSION` stays 1 for appended variants.
- Single-player = child process + localhost + normal protocol. No offline code path (§2).
- Game time is ticks; the wall clock is used only for client-side interpolation and timeouts.
- No new third-party assets this step (everything is procedural); `assets/THIRD_PARTY.md` stays unchanged.
- Tests first for logic (Rust). Godot/UI gets a headless end-to-end smoke test and a manual check.
- Conventional Commits, push after each green task and confirm CI on all three OSes.

## Review Focus
1. **Boundary flapping:** an entity oscillating across the 15-tile edge must not spam enter/leave (hysteresis). (T2)
2. **Join/leave while visible:** a player joining next to another, or disconnecting in view, produces exactly one
   enter or leave per observer; nobody is told about themselves. (T2)
3. **Server dies mid-session:** the client gets a `Disconnected` event within seconds and the scene shows it; no hang,
   no panic, even if the server is killed or the socket stalls. (T4, T6)
4. **Orphaned server:** if the client crashes or is killed, the child server exits (stdin-close watcher). (T3)
5. **Missing or broken server binary, port in use, or a slow start:** a clear error message in the scene, not a crash
   or a blank window. (T4, T6)
6. **Hostile or odd input in the client:** clicking the sky or off the ground plane sends nothing; double `connect()`
   or `walk_to` before the welcome is a no-op with a warning. (T5, T6)
7. **Interpolation under jitter:** late, early or missing `Sync` messages never teleport an entity backwards or past
   its last known server position. (T4)

## File Structure
```
shared/src/constants.rs            + INTEREST_RADIUS, INTEREST_HYSTERESIS
shared/src/protocol/mod.rs         + ServerMessage::Visibility, EntityState
server/src/world/mod.rs            interest sets, per-recipient sync (Visibility, filtered Sync)
server/src/world/interest.rs       pure visibility rules (distance, hysteresis, diff)
server/src/cli.rs, main.rs         + --exit-on-stdin-close
client-ext/src/session/mod.rs      Session: connect, handshake, reader thread, ClientEvent queue
client-ext/src/session/entities.rs EntityTable and interpolation math (pure)
client-ext/src/session/launcher.rs LocalServer: spawn child, read LISTENING, kill on drop
client-ext/src/game_connection.rs  gdext node GameConnection: thin glue, signals
client-ext/tests/e2e.rs            client session against the real in-process server
client/main.tscn, client/scripts/  dev world scene: ground grid, camera, click-to-walk, entity nodes
.github/workflows/ci.yml           godot-smoke builds the server and runs the net smoke test
docs/tech/decisions/0005-client-session-and-interest.md
```

## Design

**Interest management (server).** Each `Player` gets `known: BTreeSet<PlayerId>` (entities that recipient currently
sees; never contains itself). After the movement stage, for each recipient R and every other player P on R's plane:
P enters if `chebyshev(R, P) <= INTEREST_RADIUS` and P is unknown; P leaves if P is known and
`chebyshev > INTEREST_RADIUS + INTEREST_HYSTERESIS` (1 tile), or P left the world or changed plane. Cost is O(players²);
fine for the slice, and a chunk grid (8×8) replaces it when player counts grow (backlog).
```rust
// shared, appended to ServerMessage (index after Sync)
Visibility { tick: u64, entered: Vec<EntityState>, left: Vec<u32> }
pub struct EntityState { pub id: u32, pub position: TileCoord }
```
`Sync` keeps its shape but is **per-recipient**: it lists only moves of entities that were known before this tick and
are still known after it, plus the recipient's own move. An entity that enters view is announced with its
**post-move** position and its move this tick is omitted; one that leaves is dropped without a move. Per tick the
recipient receives `Visibility` (only if non-empty) before `Sync`. On join: `Welcome`, then `Visibility` with the
players already in range.

**Client session (pure Rust, no Godot types).**
```rust
pub enum ClientEvent {
    Welcome { player_id: u32, tick: u64, position: TileCoord },
    Entered(Vec<EntityState>), Left(Vec<u32>),
    Moved { tick: u64, moves: Vec<EntityMove> },
    Disconnected(DisconnectCause),   // Server(reason) | Closed | Io(String) | VersionMismatch
}
pub struct Session { .. }
impl Session {
    pub fn connect(addr: SocketAddr, name: &str) -> Result<Session, SessionError>; // handshake with 5 s timeout
    pub fn poll(&mut self) -> Vec<ClientEvent>;            // non-blocking, call every frame
    pub fn walk_to(&mut self, t: TileCoord, run: bool);    // sends the intent; no local prediction
}
```
A reader thread decodes frames into an `mpsc` that `poll` drains; a write failure or EOF yields one `Disconnected`.
`EntityTable` maps `id → Entity { tile, pending: VecDeque<(tick, steps)>, ... }`. The renderer asks
`position_at(now: Instant) -> (f32, f32)`: it plays each tick's steps over the following 600 ms (one tick of
display delay, so a run's two tiles split into two 300 ms halves), clamps at the last server position, and never
moves backwards.

**Local server launcher.** `LocalServer::start(path) -> Result<LocalServer, LaunchError>` spawns the binary with
`--port 0 --exit-on-stdin-close`, keeps its stdin pipe open, reads the `LISTENING <addr>` line with a 10 s timeout, and
kills the child on drop. With `--exit-on-stdin-close` the server shuts down when stdin reaches EOF, which happens when
the client dies for any reason.

**Godot glue.** `GameConnection` (a `Node`) wraps `LocalServer` + `Session`. Methods: `start_local(server_path: String)
-> bool`, `connect_to(host: String, port: int) -> bool`, `walk_to(x: int, y: int, run: bool)`, `shutdown()`,
`last_error() -> String`. Signals: `welcomed(player_id, tick, x, y, plane)`, `entities_entered(ids, xs, ys)`,
`entities_left(ids)`, `entity_moved(id, xs: PackedInt32Array, ys: PackedInt32Array, run)`, `disconnected(reason:
String)`. It polls in `_process`. Interpolated positions come from `entity_position(id) -> Vector2`.

**Dev world scene.** Flat ground plane with a grid shader (1 tile = 1 m), procedural capsule "people" in two palette
colours (self vs others), orbit camera (middle-drag and arrow keys, scroll zoom, clamped), hover tile highlight, click →
ray-to-ground → tile → `walk_to`, destination flag marker, run toggle on `R` (default walk), a status label (connection
state, tick, position). There is no terrain or collision data on the client yet; that arrives with the map exporter.

## Tasks

### Task 1: Protocol and constants
**Files:** `shared/src/constants.rs`, `shared/src/protocol/mod.rs`, `shared/src/protocol/codec.rs` (tests),
`docs/tech/protocol.md`. **Produces:** `INTEREST_RADIUS: i32 = 15`, `INTEREST_HYSTERESIS: i32 = 1`,
`ServerMessage::Visibility`, `EntityState` (derive `Clone, Debug, PartialEq, Eq, Serialize, Deserialize`).
- [ ] **Step 1:** Failing tests: round trip of `Visibility` with 0, 1 and 3 entered and with left ids; golden bytes
  for `Visibility { tick: 7, entered: [EntityState { id: 2, position: (33,32,0) }], left: [3] }` =
  `[5, 7, 1, 2, 66, 64, 0, 1, 3]`; old golden bytes unchanged.
- [ ] **Step 2:** run, see failures. **Step 3:** append the variant after `Sync` (index 5) and add the constants.
  **Step 4:** `cargo test -p shared`. **Step 5:** update `protocol.md`; commit `feat(shared): visibility message and interest constants`.

### Task 2: Interest management in the world
**Files:** create `server/src/world/interest.rs`; modify `server/src/world/{mod,player}.rs`,
`docs/tech/tick-order.md`. **Interfaces:** pure `visibility_change(was_known: bool, a: TileCoord, b: TileCoord) ->
Change` (`Enter | Leave | Keep | None`) in `interest.rs`; `World::tick` output per recipient as described in Design.
- [ ] **Step 1: failing tests** (in `interest.rs` and `world/mod.rs` using `TestWorld`):
  - `chebyshev_boundary`: distance 15 enters, 16 does not; a known entity at 16 stays, at 17 leaves; another plane never.
  - `no_flapping_at_the_edge`: an entity alternating between 15 and 16 tiles for 20 ticks yields exactly one `Entered`.
  - `join_next_to_existing_player_announces_both_ways_once`; `join_far_away_is_silent`; `nobody_is_told_about_themselves`.
  - `welcome_is_followed_by_visibility_with_players_already_in_range`.
  - `sync_lists_only_visible_movers_plus_own_move`; `entering_entity_is_announced_at_its_post_move_position_without_a_move`;
    `leaving_entity_gets_a_left_and_no_move`.
  - `leave_while_visible_sends_left_to_every_observer`; `leave_while_not_visible_sends_nothing`.
  - `digest_covers_known_sets` (two runs, same inputs, same digest; sets influence the digest).
  - Update the earlier `players_walk_independently_and_see_each_others_moves` test: A and B 4 tiles apart still see
    each other (in range).
- [ ] **Step 2:** run, see failures. **Step 3:** implement `interest.rs`, `Player::known`, `stage_visibility` (new stage between
  movement and sync) and per-recipient `Sync`; keep `BTreeMap` order everywhere. **Step 4:** full workspace tests, fmt, clippy.
  **Step 5:** update `tick-order.md` (stage 6 "world updates" gains visibility); commit `feat(server): interest management`.

### Task 3: Server exits when the parent dies
**Files:** `server/src/cli.rs`, `server/src/main.rs`, `server/tests/tcp_walk.rs`.
- [ ] **Step 1: failing tests:** `parse_args` accepts `--exit-on-stdin-close`; integration test
  `server_exits_when_stdin_closes` spawns the binary with piped stdin, reads `LISTENING`, drops stdin, and waits up to 5 s
  for the process to exit with code 0.
- [ ] **Step 2:** run, see failures. **Step 3:** with the flag, spawn a blocking task reading stdin to EOF, then trigger
  the same graceful shutdown as ctrl-c. **Step 4:** tests, clippy. **Step 5:** commit `feat(server): exit when stdin closes`.

### Task 4: Client session, entity table, launcher (pure Rust)
**Files:** create `client-ext/src/session/{mod,entities,launcher}.rs`, `client-ext/tests/e2e.rs`; modify
`client-ext/Cargo.toml` (`[dev-dependencies] server`, `tokio`), `client-ext/src/lib.rs`. **Interfaces:** see Design;
`EntityTable::{apply(&mut self, ClientEvent, now: Instant), position_at(&self, id: u32, now: Instant) -> Option<(f32, f32)>,
ids(&self) -> Vec<u32>}`.
- [ ] **Step 1: failing tests**
  - `entities.rs` (pure, fake `Instant`s): `walk_interpolates_one_tile_per_tick`; `run_splits_two_tiles_into_two_halves`;
    `never_moves_backwards_or_past_the_last_step` (late tick, duplicate tick, tick gap); `idle_entity_holds_position`;
    `left_entity_is_removed`; `enter_places_entity_without_animation`.
  - `e2e.rs` (in-process `start_server` on port 0, 5 ms ticks, real `Session`): `connect_receives_welcome`;
    `walk_to_produces_moved_events_ending_at_the_target`; `two_sessions_see_each_other_enter_and_move`;
    `far_apart_sessions_never_see_each_other` (spawn one session far via two walks beyond 15 tiles, check no `Entered`);
    `server_stop_yields_one_disconnected_event`; `connect_to_dead_port_errors_cleanly`;
    `version_mismatch_is_reported` (test hook that sends `PROTOCOL_VERSION + 1`); `poll_never_blocks`.
  - `launcher` tests (in `e2e.rs`; they re-run the test binary itself as a fake server selected by an env var, so no
    dependency on the real server binary or on a circular dev-dependency): `launcher_reads_listening_line`;
    `launcher_kills_child_on_drop` (the fake writes its pid; after drop the process is gone within 2 s);
    `launcher_times_out_when_nothing_is_printed` (short timeout, returns `LaunchError::Timeout`, child killed);
    `launcher_reports_missing_binary` (`LaunchError::NotFound`); `launcher_reports_child_exiting_early`. The real binary
    is covered by Task 3's stdin-close test and by the Godot net smoke test.
- [ ] **Step 2:** run, see failures. **Step 3:** implement; the reader thread owns a clone of the stream, `Session::drop` shuts
  the socket down so the thread ends. **Step 4:** tests (repeat 10×, check for flakiness), fmt, clippy.
  **Step 5:** commit `feat(client-ext): session, entity interpolation and local server launcher`.

### Task 5: gdext glue
**Files:** create `client-ext/src/game_connection.rs`; modify `client-ext/src/lib.rs`, `client/rustbloom.gdextension` if
needed. **Interfaces:** `GameConnection` as in Design.
- [ ] **Step 1:** Add `--quit-after-net-smoke` handling to `client/main.gd` as a failing check first: `godot --headless --path client --
  --quit-after-net-smoke --server=<path>` must print `NET_OK:<player_id>:<x>:<y>` after start, welcome, a 3-tile walk and
  arrival; currently it prints nothing and exits 1.
- [ ] **Step 2:** run, see the failure. **Step 3:** implement `GameConnection` (`#[class(base = Node)]`): polls in `process`, translates
  `ClientEvent`s to signals, guards against double `connect_to` and `walk_to` before `Welcome` (warning, no-op), and surfaces
  `last_error()`. **Step 4:** `cargo build -p client-ext`, run the net smoke test locally. **Step 5:** commit
  `feat(client-ext): GameConnection node`.

### Task 6: Dev world scene and CI smoke
**Files:** `client/main.tscn`, `client/main.gd` (thin), `client/scripts/{world_view,camera_rig,entity_view,grid.gdshader}`,
`.github/workflows/ci.yml`, `docs/tech/versions.md` (nothing new expected).
- [ ] **Step 1:** Behaviours: ground plane with grid shader; camera rig (middle-drag orbit, arrow keys, scroll zoom clamped);
  hover tile highlight; click on ground → `walk_to`; click that misses the plane sends nothing; destination flag; capsule
  entities created/removed from `entities_entered/left`, moved each frame from `entity_position`; status label showing
  connection state and tick; a visible "disconnected: <reason>" banner on `disconnected`, and a "could not start server:
  <error>" banner on launch failure.
- [ ] **Step 2:** Extend the smoke test to a second scripted client: after the local player welcomes, a second `Session`
  (test-only arg `--smoke-peer`) joins, and the smoke asserts `entities_entered` for it and its removal after it leaves.
- [ ] **Step 3:** CI `godot-smoke`: add `cargo build -p server` and pass `--server=target/debug/server[.exe]`; assert `NET_OK:`
  alongside `EXT_OK:` on all three OSes.
- [ ] **Step 4:** Manual check by the user: `cargo build -p server -p client-ext`, open `client/` in Godot or run it, walk
  around with two instances. I will report what I could and could not verify myself (I can run headless and capture a
  screenshot if the machine allows it; otherwise visual feel needs your eyes).
- [ ] **Step 5:** commit `feat(client): dev world scene with click-to-walk and entity views`; push; confirm CI on 3 OSes.

### Task 7: Docs
ADR 0005 (client session lives in `client-ext` as a pure module tested against the in-process server; interest radius,
hysteresis and O(n²) now; child process lifetime via stdin close); CLAUDE.md §10 checkboxes that are now truly done, §12
system map and §13 commands (run the client, the smoke tests); `docs/tech/protocol.md`; `docs/backlog.md` (chunk-grid
interest, real character kit and terrain, reconnect). Commit `docs: client connection and interest management`.

## Decisions I'll make (one-liners, CLAUDE.md §11.5)
- Client networking is blocking std TCP on a thread, not tokio: `client-ext` stays light and Godot-friendly.
- The pure client session lives inside `client-ext` (module + e2e tests with the server as a dev-dependency), not in a new crate.
- `Visibility` is a new appended message; `Sync` keeps its wire shape and becomes per-recipient.
- Interest: Chebyshev distance, radius 15, leave at 17 (hysteresis 1), O(n²) until a chunk grid is needed.
- The child server dies with the client via stdin close, with no platform-specific job objects.
- Client display runs one tick behind the server so interpolation is always smooth.

## Out of scope
Login, accounts and persistence (step 5, its own plan); map/terrain/collision data on the client and the map exporter; real
character models and art; minimap, windows/UI chrome, right-click menus and examine; reconnect; chat; client Luau VM; NPCs.

## Open questions
1. **Scope split.** This plan stops at "connected, seeing others, walking"; login + SQLite persistence is step 5 with its own
   plan. The first-session M1 ordering is not recorded in the repo, so I'd also write `docs/plans/m1-roadmap.md` listing the
   remaining steps for you to approve. OK?
2. **Dev-view art.** The scene uses procedural capsules and a grid plane with no terrain, labelled as a dev view, until
   the map exporter and a real character kit exist. Acceptable for this step, given CLAUDE.md's "placeholders must look legit"?
3. **Interest numbers.** Radius 15, leave at 17 (1 tile hysteresis). OK?
4. **Run.** Default walk, `R` toggles run for subsequent clicks. Prefer default run, or a different key?
5. **Finding the server binary.** `--server=<path>` user arg, defaulting to `<repo>/target/debug/server[.exe]`. Packaging and
   release paths come later. OK?
6. **CI cost.** The Godot smoke job now also builds the server on every OS (extra build time, mostly cached). Fine?

## Outcome (what differed from this plan)
- `GameConnection` is **polled** (`poll_events()` returns dictionaries), not signal-driven: gdext panics on re-entrant borrows
  from signal handlers. ADR 0005.
- `ClientEvent::Entered` and `Left` carry the tick (needed to reject stale moves for an entering entity); `Session::connect_with`
  and `ConnectOptions` exist so tests can set timeouts and the announced protocol version.
- The launcher tests re-run the test binary as a fake server instead of using the real binary; the real binary is covered by the
  server crate's stdin-close tests and the Godot smoke tests.
- The peer-joins check moved from the net smoke test into a separate world smoke test that exercises the real scene
  (`--quit-after-world-smoke`). Smoke modes got a 60 s watchdog.
- Added `GameConnection.server_port()` and a windowed dev screenshot script (`--screenshot=`), not in the original plan.
- Not verified by me: interactive feel (camera speeds, hover tracking, run toggle). Needs a person at the keyboard.
