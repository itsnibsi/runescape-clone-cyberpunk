# Accounts, characters and persistence Implementation Plan (M1 step 5)

Status: **done 2026-12-07** (all seven open questions answered yes; name limit raised to 16)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Log in with a name, get your character back exactly where you left it: after a logout, after a server restart,
and after the client is killed. The first persistence the economy and skills will build on.

**Architecture:** A single persistence actor (one tokio task, one ordered command queue) owns the database. The tick
thread never touches IO: it hands the actor save requests through a channel, and connection tasks load a character
through the same queue before the player joins the world, so a logout followed by an immediate login always sees the
fresh save. Characters are stored as a versioned JSON snapshot with forward migrations.

**Tech Stack:** `sqlx` 0.9.1 (SQLite now, repository traits so Postgres fits later), `serde_json` 1.0.156 (new),
`tempfile` 3.27.0 (new, dev only), existing tokio, `shared` protocol.

**Spec:** `CLAUDE.md` §4 (persistence: repository traits, save on logout and every ~100 ticks staggered, snapshot schema
versioning that migrates forward, never just fails), §2 (server authoritative, process model), §10 (login and persistence
checkboxes), ADR 0003 (runtime-checked queries), ADR 0004; `docs/plans/m1-roadmap.md` step 5.

## Global Constraints
- The tick thread never waits on IO: saves are fire-and-forget; loading happens before a player joins the world.
- Repository traits (`AccountRepo`, `CharacterRepo`) with a SQLite implementation; same migrations should work on Postgres
  later; runtime `sqlx` queries only (ADR 0003, no `query!` macros).
- A save that cannot be read is **never silently replaced**: the login is refused and the row is left untouched.
- Game logic stays deterministic: wall-clock timestamps are stored for bookkeeping only, never read by the world.
- Snapshots carry `schema_version`; every old version must load via a migration chain (tests keep a fixture per version).
- Protocol enums are append-only; changes that are not append-only bump `PROTOCOL_VERSION` (this step bumps it to 2).
- "Rustbloom" appears only in `shared/src/branding.rs` (the database file name comes from the CLI, not a constant).
- Tests first for logic; Conventional Commits; push after each green task and confirm CI on all three OSes.

## Review Focus
1. **Corrupt, empty or future-version snapshot:** login refused with a clear reason, the row untouched, the server keeps
   running. Never a panic, never a fresh character over someone's save. (T2, T5)
2. **Logout then immediate re-login (same name, milliseconds apart):** the new session sees the position from the logout
   save. (T3, T5)
3. **Two logins of the same name at once:** exactly one wins; the other is told "already logged in". (T5)
4. **Names:** empty, 1-2 chars, 13+ chars, only spaces, leading/trailing/double spaces, mixed case collisions
   (`Bob`/`bOB`), Unicode look-alikes and control characters, SQL metacharacters (`'; DROP TABLE`). All handled by validation
   plus parameterised queries. (T2, T5)
5. **Server killed without a graceful stop:** at most one autosave interval of progress is lost and the database file is
   not corrupted (WAL mode, every save is one transaction). (T3)
6. **Saved position is now blocked, off the loaded map, or on another plane:** the player is placed at the spawn instead
   of inside a wall. (T4)
7. **Database missing, read-only, locked or full:** startup says so clearly; at runtime a failed save is logged loudly,
   retried, and never stalls or crashes the tick. (T3, T5)
8. **Save storm:** a slow database must not grow memory without bound: saves are coalesced per character (latest wins). (T3)

## File Structure
```
shared/src/protocol/mod.rs         PROTOCOL_VERSION = 2; ClientMessage::Login; ServerMessage::LoginReply; EntityState.name
shared/src/names.rs                validate_name / canonical form, shared by server and client
server/migrations/0002_accounts_characters.sql
server/src/persist/mod.rs          traits, CharacterSnapshot, errors, public API
server/src/persist/snapshot.rs     versioned snapshot + migration chain + fixtures
server/src/persist/sqlite.rs       SqliteStore: AccountRepo + CharacterRepo
server/src/persist/actor.rs        Persistence actor: Save/Load/Flush/Shutdown, coalescing, retry
server/src/world/{mod,player}.rs   PlayerProfile on join, SaveRequest on leave and on the autosave stage
server/src/net.rs                  login flow in the connection task, online-set guard, flush on stop
server/src/cli.rs, main.rs         --db <path>
client-ext/src/session/mod.rs      login in connect; SessionError::LoginRejected
client-ext/src/game_connection.rs  start_local(path, db_path, name), login errors
client/scripts/login_screen.gd     minimal name field + Play button, remembers the last name
docs/design/persistence.md, docs/tech/decisions/0006-persistence-actor.md
```

## Design

**Data model** (`0002_accounts_characters.sql`; portable SQL, `INTEGER PRIMARY KEY` ids, unix-seconds timestamps):
```sql
accounts   (id, username TEXT NOT NULL, username_key TEXT NOT NULL UNIQUE, password_hash TEXT NULL, created_at, last_login)
characters (id, account_id REFERENCES accounts, name TEXT NOT NULL, name_key TEXT NOT NULL UNIQUE,
            schema_version INTEGER NOT NULL, data TEXT NOT NULL, created_at, updated_at)
```
`*_key` is the canonical comparison form (see names). `password_hash` stays NULL for local accounts; the online account
service fills it later. One character per account for now (the schema allows more).

**Names** (`shared::names`): trimmed, inner whitespace runs collapsed to one space, 3-16 characters, ASCII letters,
digits and single spaces, underscore and hyphen; must contain a letter or digit; not all digits. `canonical_key` =
lowercase with spaces, underscores and hyphens treated as one separator, so `Bob Smith`, `bob_smith` and `BOB-SMITH`
collide. Validation lives in `shared` so the client can reject early; the server always re-validates.

**Snapshot.**
```rust
pub const CURRENT_SCHEMA: u32 = 1;
pub struct CharacterSnapshot { pub position: TileCoord }       // grows with inventory, skills, vars
pub fn decode(version: u32, json: &str) -> Result<CharacterSnapshot, SnapshotError>   // applies migrations in order
pub fn encode(&CharacterSnapshot) -> (u32, String)
```
Additive changes use `#[serde(default)]`; anything else adds a `migrate_vN_to_vN+1` step. A version newer than the server
knows is an error (`SnapshotError::FromFuture`), never a downgrade.

**Persistence actor.** One tokio task owning the store, fed by a bounded `mpsc<Command>`:
`Load { name, reply }` (finds or creates the account and character, returns `LoadedCharacter { character_id, account_id,
display_name, snapshot, is_new }`), `Save(SaveRequest { character_id, snapshot })`, `Flush(reply)` and `Shutdown(reply)`.
Commands run strictly in order, which is the whole ordering guarantee. Pending saves are coalesced per character while the
actor is busy; a failed save is retried with backoff and logged at `error`. `PersistHandle` is the cloneable sender; the
tick thread uses its non-async `try_save` (never blocks; a full queue coalesces into a small shared pending map instead
of dropping data).

**Login flow.** After the existing handshake the connection task expects `ClientMessage::Login { name }` within the
handshake timeout, validates the name, claims it in the shared online set (`Mutex<HashSet<name_key>>`, released when the
connection task ends), asks the actor to `Load`, and answers `ServerMessage::LoginReply(Accepted | Rejected(reason))`.
Only then does it emit `NetEvent::Connected { conn, outbound, profile }`. The world's `Join` carries the profile
(`character_id`, display name, snapshot position).
```rust
pub enum LoginRejection { InvalidName, AlreadyLoggedIn, DataUnreadable, ServerBusy }   // appended wire enum
```

**World side.** `Player` gains `character_id` and `name`. `Leave` queues a `SaveRequest` with the last position. The
"persistence flush scheduling" stage (tick-order stage 7) queues one for each player whose `(tick + conn id) % 100 == 0`,
staggered so saves do not bunch up. `World::drain_saves()` hands them to the runner after each tick; on shutdown the
runner saves everyone, then the server awaits `Persistence::shutdown`. A joining player whose saved tile is blocked,
unloaded or on another plane starts at the spawn. `EntityState` gains `name` so other players' tags show real names.

**Client.** `Session::connect` performs the login (name from `ConnectOptions::login_name`) and returns
`SessionError::LoginRejected(reason)` on refusal; `GameConnection.start_local(server_path, db_path, name)` passes
`--db <path>`; the dev scene shows a small login screen (name field, Play, error label) unless `--name=` is given.
The database lives in Godot's per-user data directory.

## Tasks

### Task 1: Protocol v2
**Files:** `shared/src/protocol/{mod,codec,handshake}.rs`, `shared/src/names.rs`, `shared/src/lib.rs`,
`docs/tech/protocol.md`. **Produces:** `PROTOCOL_VERSION = 2`; `ClientMessage::Login { name: String }` (index 3);
`ServerMessage::LoginReply(LoginReply)` (index 6, after `Visibility`) with `LoginReply::{Accepted, Rejected(LoginRejection)}`;
`EntityState { id, position, name }`; `shared::names::{validate_name(&str) -> Result<String, NameError>, canonical_key(&str) -> String}`.
- [ ] **Step 1: failing tests:** round trips of the new messages; golden bytes for `Login`, `LoginReply::Accepted` and an
  `EntityState` with a name; the Hello golden bytes change deliberately to version 2 (note why in the test); names: every
  Review Focus case (accepted: `Bob`, `Mara Voss`, `a_b-c1`; rejected: empty, `ab`, 17 chars, `   `, `12345`, `bo\u{0301}b`,
  `Bob\n`, `a'; DROP`, `Ünï`, emoji), spaces collapsed and trimmed, `canonical_key("Bob Smith") == canonical_key("BOB_smith")`,
  version mismatch test now uses 3 vs 2.
- [ ] **Step 2:** run, see failures. **Step 3:** implement. **Step 4:** `cargo test --workspace` (server and client-ext
  compile again with their callers fixed minimally: handshake-only tests send a `Login`, which is finished in T5/T6; until
  then those tests are marked and fixed in their own tasks, so this commit keeps CI green by updating them to the new flow).
- [ ] **Step 5:** commit `feat(shared): protocol v2 with login and names`.

### Task 2: Storage, snapshots and repositories
**Files:** `server/migrations/0002_accounts_characters.sql`, `server/src/persist/{mod,snapshot,sqlite}.rs`, `server/src/db.rs`
(WAL, busy timeout, foreign keys, file creation), `server/Cargo.toml` (`serde_json`, dev `tempfile`).
**Interfaces:**
```rust
pub trait AccountRepo { async fn find_or_create(&self, username: &str, key: &str, now: i64) -> Result<Account, StoreError>; }
pub trait CharacterRepo {
    async fn load_or_create(&self, account: &Account, name: &str, key: &str, now: i64, spawn: CharacterSnapshot)
        -> Result<LoadedCharacter, StoreError>;
    async fn save(&self, character_id: i64, snapshot: &CharacterSnapshot, now: i64) -> Result<(), StoreError>;
}
```
- [ ] **Step 1: failing tests** (in-memory SQLite and a `tempfile` file): account created once and found again, case and
  separator variants map to the same account; a new character starts from the given spawn snapshot and `is_new` is true;
  save then load returns the saved position; `updated_at` moves; two characters cannot share a `name_key`; snapshot fixtures:
  a hand-written v1 JSON loads, JSON with extra unknown fields loads (forward-tolerant), a `schema_version` of 99 is
  `FromFuture`, garbage JSON is `Corrupt`, and **a corrupt row stays byte-for-byte unchanged after a failed load**;
  SQL-metacharacter names round trip as plain text; database file is created if missing, a read-only or missing directory
  gives `StoreError::Open` with the path in the message; the migration chain test runs v1 through all steps (only one now,
  but the harness is in place).
- [ ] **Step 2:** run, see failures. **Step 3:** implement (parameterised queries only; save and character creation each one
  transaction). **Step 4:** tests, fmt, clippy. **Step 5:** commit `feat(server): sqlite account and character repositories`.

### Task 3: Persistence actor
**Files:** `server/src/persist/actor.rs`, `server/src/persist/mod.rs`.
**Interfaces:** `Persistence::start(store: impl AccountRepo + CharacterRepo + Send + 'static) -> (PersistHandle, Persistence)`;
`PersistHandle::{load(name) -> Result<LoadedCharacter, LoadError>, try_save(SaveRequest), flush() , clone}`;
`Persistence::shutdown(self)` drains the queue and returns.
- [ ] **Step 1: failing tests** (in-memory store, plus a fake store that is slow or failing on demand): save-then-load returns the
  saved snapshot; **100 save/load pairs interleaved from many tasks never observe a stale position**; `shutdown` writes every
  queued save; 10 000 saves for one character while the store is blocked end up as one write of the newest snapshot (memory
  stays bounded); a failing store is retried and the save lands once it recovers, with an `error` log; `try_save` never blocks
  even when the queue is full; a load of an unreadable character returns `LoadError::Unreadable` and does not create a new one.
- [ ] **Step 2:** run, see failures. **Step 3:** implement. **Step 4:** run the actor tests 20 times, check for flakiness.
  **Step 5:** commit `feat(server): persistence actor with ordered saves and loads`.

### Task 4: World integration
**Files:** `server/src/world/{mod,player}.rs`, `server/src/harness.rs`, `docs/tech/tick-order.md`.
**Interfaces:** `PlayerProfile { character_id: i64, name: String, position: TileCoord }`;
`WorldInput::Join(ConnId, PlayerProfile)`; `World::drain_saves(&mut self) -> Vec<SaveRequest>`; `TestWorld::join()` keeps working with
a default profile and `join_as(name, position)` is added.
- [ ] **Step 1: failing tests:** a joining player appears at the profile position; a blocked, unloaded or other-plane position
  falls back to the spawn; `Leave` queues exactly one save with the last position (also after walking, also when the same
  tick had a `WalkTo`); autosave: over 300 ticks each of 5 players is saved exactly 3 times and no tick saves more than one
  of them when ids are consecutive (staggering); no saves for players who already left; the digest covers character id and
  name; `Visibility.entered` carries the name; `leave_mid_path` still passes.
- [ ] **Step 2:** run, see failures. **Step 3:** implement; the runner drains saves after each tick and sends them with
  `try_save`; on shutdown it saves all remaining players first. **Step 4:** tests, clippy. **Step 5:** update `tick-order.md`
  (stage 7 implemented); commit `feat(server): world saves characters on leave and every 100 ticks`.

### Task 5: Login flow, wiring and restart tests
**Files:** `server/src/net.rs`, `server/src/tick.rs` (event now carries the profile), `server/src/cli.rs`, `server/src/main.rs`,
`server/tests/tcp_walk.rs` (updated for login), `server/tests/persistence.rs`, `docs/design/persistence.md`,
`docs/tech/decisions/0006-persistence-actor.md`, `docs/tech/protocol.md`, `CLAUDE.md` §12/§13.
**Interfaces:** `ServerConfig { db_path: PathBuf, .. }` (`:memory:` allowed), `--db <path>` (default `rustbloom.db` in the working
directory); `RunningServer::stop` drains the tick thread, then the persistence actor.
- [ ] **Step 1: failing integration tests** (real sockets, temp database files):
  - `login_then_welcome_at_spawn_for_a_new_character`; `login_before_hello_closes_connection`; `walkto_before_login_closes`.
  - `invalid_names_are_rejected` (the Review Focus list, each gets `Rejected(InvalidName)` and the connection closes).
  - `same_name_twice_is_rejected_while_online` and `two_simultaneous_logins_exactly_one_wins` (race 20 times).
  - `position_survives_logout_and_immediate_relogin`; `position_survives_a_graceful_restart` (stop, start a new server on the
    same file, log in); `autosave_bounds_loss_when_the_process_is_killed` (spawn the real binary, walk, wait just over one
    autosave interval at a short interval flag, kill -9, restart, position is the autosaved one, database opens cleanly).
  - `corrupt_character_row_refuses_login_and_leaves_the_row_alone`; `unwritable_database_path_fails_startup_clearly`.
  - `blocked_saved_position_falls_back_to_spawn` (edit the row, log in).
  - the existing handshake/walk/interest tests updated to log in.
- [ ] **Step 2:** run, see failures. **Step 3:** implement; `main` prints the database path to stderr. A hidden `--autosave-ticks <n>`
  flag exists only so the kill test does not need 60 s. **Step 4:** tests 10 times, fmt, clippy, full workspace.
- [ ] **Step 5:** docs; commit `feat(server): login, persistence wiring and restart tests`. Push, CI on all three OSes.

### Task 6: Client login and the dev scene
**Files:** `client-ext/src/session/mod.rs`, `client-ext/src/game_connection.rs`, `client-ext/tests/e2e.rs`,
`client/scripts/{login_screen,world_view,net_smoke,world_smoke}.gd`, `client/main.gd`, `.github/workflows/ci.yml`.
**Interfaces:** `ConnectOptions::login_name: String`; `SessionError::LoginRejected(LoginRejection)`;
`GameConnection.start_local(server_path, db_path, name) -> bool`, `connect_to(host, port, name)`; the world view takes `--name=`.
- [ ] **Step 1: failing tests:** e2e: login accepted returns a welcome; rejected name returns `LoginRejected(InvalidName)`;
  duplicate name returns `AlreadyLoggedIn`; entities carry names; Godot net smoke extended: log in as `smoke`, walk 3 tiles,
  `shutdown()`, start again on the same database, log in, and assert the position is where it was (`PERSIST_OK:x:y`);
  world smoke uses `--name=`; a login-screen smoke (`--quit-after-login-smoke`) instantiates the screen, submits an invalid
  name, expects the error label text and no server process, then submits a valid one and expects the world view.
- [ ] **Step 2:** run, see failures. **Step 3:** implement the Rust side, then the screen (name `LineEdit`, Play button, error
  label, last name remembered in `user://login.cfg`, `Enter` submits, no network until Play). Entity tags use names.
- [ ] **Step 4:** run all three smoke tests 5 times; windowed screenshot of the login screen and the world for my own check.
  **Step 5:** commit `feat(client): login screen and persistent characters`. Push, CI on all three OSes.

### Task 7: Docs
`docs/design/persistence.md` (data model, snapshot versioning rules and how to add a migration, the ordering guarantee, save
triggers and what is lost on a hard kill), ADR 0006, CLAUDE.md §10 notes and §12/§13, the roadmap (step 5 done, audit log moved
to step 10), backlog. Commit `docs: accounts and persistence`.

## Decisions I'll make (one-liners, CLAUDE.md §11.5)
- One persistence actor with an ordered queue; the tick thread never does IO.
- Characters are JSON snapshots with `schema_version` and a migration chain, not one column per field (it will hold inventory, skills and vars).
- Canonical name keys collapse case, spaces, underscores and hyphens, so look-alike names collide.
- The online-set guard lives in the net layer (it is session bookkeeping, not world state).
- Saves are coalesced per character and retried; the world is never told about database trouble.
- `PROTOCOL_VERSION` goes to 2 because `Hello` now leads into a login instead of straight into the world.
- The item audit log (CLAUDE.md §4) moves to step 10, where items first exist.

## Out of scope
Passwords and the online account service, multiple characters per account and character creation screens, inventory, skills and vars
in the snapshot (they join as their systems arrive), Postgres, the audit log, a "logout" button, account deletion, name changes.

## Open questions
1. **Login model.** Name only, no password: this is a local single-player profile, and passwords belong to the later online account
   service (the column is reserved). OK?
2. **One character per account, created on first login** with the name you typed (no separate creation screen). OK?
3. **Name rules** as above (3-16 chars, ASCII letters/digits/space/underscore/hyphen, look-alikes collide). OK, or looser?
4. **Wire changes:** protocol version 2, and other players' tags show real names. OK?
5. **Database location.** The client passes `<Godot user data dir>/rustbloom.db` (Windows: `%APPDATA%\\Godot\\app_userdata\\<project>`),
   and the server defaults to `rustbloom.db` in its working directory when run by hand. The file name is a CLI value, not baked into
   code. OK?
6. **Autosave** every 100 ticks (60 s) per player, staggered, plus on logout and shutdown, as CLAUDE.md suggests. OK?
7. **Login screen** is a minimal dev screen (name field, Play) until the real UI framework in step 9; `--name=` skips it for tests. OK?

## Outcome
- Done as planned, with these differences: `serde_json` is 1.0.157 (the plan said .156); a rejected login closes the connection
  (the protocol comment first said it stays open); the client-side Rust and the Godot call sites changed in Task 5's commit
  because the server no longer accepts a connection without a login, and Task 6 added the screen and smokes.
- Found along the way: a plain F5 start only printed the extension check and never opened the world view, so the earlier
  "press F5 to play" note in CLAUDE.md was wrong. The login screen is now the default start.
- The tests that covered the ordering guarantee passed even with the actor's write-before-load removed; a test for a load right
  after the database recovers (`a_load_right_after_recovery_writes_pending_saves_first`) now pins it.
- Not verified by me: interactive feel of the login screen with a real keyboard (focus, Enter), and a real window close
  during play (the child server should save and exit).
