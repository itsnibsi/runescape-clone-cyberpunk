# 0006 Persistence actor, snapshots and login

Status: accepted (2026-12-07)

## Decisions
- **One persistence actor owns the database** (`server/src/persist/actor.rs`): a tokio task fed by an ordered command queue
  (load, flush, wake-up, shutdown). The world itself performs no database IO. The tick runner submits saves through
  `PersistHandle::submit_save`; normally this hand-off is immediate, but the bounded backlog deliberately applies tick-thread
  backpressure at its configured capacity (see ADR 0014).
- **Saves are coalesced per character** in a shared map (newest queued snapshot wins), with explicit limits for pending/in-flight
  character saves and audit entries. If either limit is reached, the tick thread waits for committed writes to release capacity;
  state and audit records are not silently discarded to keep the simulation running. Before the actor handles *any* command it
  writes pending data, so a load queued after a save sees it. A failed write is retained and retried every `retry_interval`;
  a load that would return a character with an unwritten save is refused rather than answered with stale data.
- **Characters are versioned JSON snapshots** (`CharacterSnapshot`, `schema_version`) in one `data` column, not a column per
  field: the snapshot will grow inventory, skills and vars. Older versions migrate forward through `MIGRATIONS`; a newer version
  or garbage is `Unreadable`, and **an unreadable row is never overwritten** (login is refused with `DataUnreadable`, no
  replacement character is created).
- **Repositories are traits** (`AccountRepo`, `CharacterRepo`) with `impl Future + Send` methods so the generic actor can be
  spawned; `SqliteStore` is the only implementation. Parameterised runtime queries only (ADR 0003).
- **Login is name only.** `Hello`, then `Login { name }`, then `LoginReply`. One account and one character per name, created on
  first login. `password_hash` is a nullable column reserved for the online account service. Names follow `shared::names`
  (3-16 characters, ASCII letters, digits, space, underscore, hyphen, at least one letter); the uniqueness key lowercases and
  drops spaces, underscores and hyphens, so look-alike names collide. A rejected login closes the connection.
- **Online guard:** an `OnlineSet` of canonical keys. A claim is taken during login and released by the tick thread only
  *after* the tick that processed the connection's `Leave` has queued its final save. That ordering plus the actor's
  write-before-anything rule is what makes logout followed by an immediate login see the fresh position. A relogin in that
  window can briefly get `AlreadyLoggedIn` and should retry.
- **Save triggers:** on leave, every `autosave_ticks` (600 ticks by default) per player, offset by connection id
  (`stage_autosave`, tick stage 7), and for everyone still online when the server stops. A hard kill loses at most one
  autosave interval (60 seconds at the default cadence).
- A saved position that is blocked or off the loaded map falls back to the spawn instead of stranding the character.
- **Protocol 2:** `Login` / `LoginReply` appended; `EntityState` gained `name`, which is a breaking change, so
  `PROTOCOL_VERSION` is 2.
- The database path is a CLI value (`--db`, default `rustbloom.db`, `:memory:` allowed); the library default is `:memory:` so
  tests never write into the working directory. `--autosave-ticks` exists only so the kill test need not wait 60 s.
