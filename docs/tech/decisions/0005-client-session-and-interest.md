# 0005 Client session, interest management and the dev view

Status: accepted (2026-12-06)

## Decisions
- **The client's networking and entity logic is plain Rust with no Godot types** (`client-ext/src/session/`): `Session`
  (blocking handshake, reader thread, `ClientEvent` queue), `EntityTable` (tick interpolation) and `LocalServer` (child
  process). It lives inside `client-ext`, not in a new crate. Its end-to-end tests use the server as a dev-dependency
  and run it in-process over real TCP. The Godot node `GameConnection` is a thin wrapper.
- **Blocking std TCP on a thread, not tokio**, in the client: the extension stays small and Godot owns the main loop.
- **`GameConnection` is polled, not signal-driven.** `poll_events()` returns dictionaries; GDScript calls it once per
  frame. gdext panics on re-entrant borrows, and a signal handler that called back into the node (for example
  `walk_to` from a `welcomed` handler) would do exactly that.
- **Interest management** is per recipient (`Player::known`), Chebyshev distance on the same plane: enter at
  <= `INTEREST_RADIUS` (15; 40 since ADR 0029), leave beyond 17 (`INTEREST_HYSTERESIS` = 1) so edge-walkers do not flap. `Visibility`
  (entered/left) precedes `Sync`; `Sync` carries only visible movers plus the recipient's own move. Entering entities
  are announced at their post-move position with no move that tick. The scan is O(players squared); a chunk grid
  replaces it when player counts need it (backlog).
- **Interpolation:** each tick's steps play over the 600 ms after the message arrives (one tick of display delay). Early
  ticks queue, late ones start on arrival, backlogs over two ticks fast-forward, stale or duplicate ticks are ignored.
  The drawn position never moves backwards and never passes the last server position (property-tested with jitter).
- **Single-player process lifetime:** the client spawns the server with `--port 0 --exit-on-stdin-close`, keeps the
  child's stdin pipe open and reads the `LISTENING <addr>` line. When the client dies for any reason the server sees
  stdin EOF and shuts down; `LocalServer::stop` / `Drop` close stdin first (graceful, so later save-on-shutdown works)
  and kill after a grace period.
- **Headless verification:** `--quit-after-net-smoke` (client starts the server, joins, walks) and
  `--quit-after-world-smoke` (the dev scene: click path, flag, sky-click guard, second player joining and leaving) run
  in CI on all three OSes. Every smoke mode has a 60 s watchdog so a broken script fails instead of hanging the job.

## Consequences
- The dev view has no terrain or collision data (it arrives with the map exporter), uses procedural capsules and a grid
  shader, and is labelled as a dev view in its status line.
- Visual feel, input responsiveness and camera tuning cannot be checked headless; they need a person at the keyboard.
