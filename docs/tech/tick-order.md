# Tick order

Code: `server/src/world/mod.rs` (`World::tick`). One tick = 600 ms (`shared::constants::TICK_MS`). Everything inside a
tick is deterministic for a given input list and world state: players are processed in `PlayerId` order, containers
are ordered (`BTreeMap`), and there is no wall clock and no RNG in the world yet.

| # | Stage | Status | Notes |
|---|---|---|---|
| 1 | Input queue | **implemented** | Drained `Join(conn, profile)` / `Intent` / `Leave` in arrival order. At most 8 messages per connection are handled per tick (`max_intents_per_player_per_tick`); the rest are dropped. `WalkTo` records the latest target per player and one pathfind per player runs after the queue. The target plane always comes from the server |
| 2 | Scripts and timers | planned | Luau handlers, timers, queued script resumes |
| 3 | Movement | **implemented** | Each player consumes 1 tile (walk) or 2 (run) of its path; the first step happens in the same tick the intent arrived |
| 4 | Combat | planned | |
| 5 | NPC AI | planned | |
| 6 | World updates | **partly implemented** | Visibility: each player's `known` set is updated from positions after movement (see below). Respawns, ground-item timers and object changes are planned |
| 7 | Persistence flush scheduling | **implemented** | `World::stage_autosave` queues one save per player every `autosave_ticks` (100) ticks, offset by connection id so saves spread out; leaves queue a save too. The world only collects `SaveRequest`s (`drain_saves`); the tick runner hands them to the persistence actor with a non-blocking `try_save`, so the tick never waits on the database |
| 8 | Outbound sync | **implemented** | Per recipient, in player-id order: `Visibility` (if anything entered or left), then `Sync` with the visible moves. Stages 6 and 8 run in one pass (`World::stage_views`) |

`World::tick(inputs) -> Vec<Outbound>` is pure and synchronous. The tick thread (`server/src/tick.rs`, `TickRunner`; sockets in `server/src/net.rs`, see ADR 0004) owns
the world and paces it:

- Fixed schedule (`Schedule`): slots are multiples of the interval, so there is no drift. A tick that finishes after the
  next slot is logged (`warn`, "overran its slot") and the schedule resets to now; missed ticks are **not** run back to
  back.
- Before each tick the runner drains up to `MAX_EVENTS_PER_TICK` (8192) `NetEvent`s with `try_recv`; that list, in
  arrival order, is the input queue. Connections it dropped last tick are added as `Leave`s first.
- After the tick it routes `Outbound`s with `try_send`. A full or closed per-connection queue drops that connection
  (removing the sender closes the writer task, which closes the socket); the world gets a `Leave` next tick.
- Timing: every tick logs `drain_us`, `world_us`, `route_us`, `total_us` and the player count at `debug`; `warn` over
  the soft budget (50 ms), `error` over the hard one (600 ms).
- Shutdown (`TickHandle::shutdown`, or dropping the handle) stops after the current tick; every live connection gets
  `Disconnect { ServerShutdown }`.

## Interest management
`server/src/world/interest.rs` holds the pure rule; `Player::known` the per-recipient state. Distance is Chebyshev on the
same plane. An unknown entity **enters** at distance <= `INTEREST_RADIUS` (15); a known one **leaves** only beyond
`INTEREST_RADIUS + INTEREST_HYSTERESIS` (17), or when it leaves the world or changes plane, so walking along the edge does
not flap. A recipient never knows itself.

- Entered entities are announced at their post-move position, and their move that tick is **not** sent; entities that
  leave get a `left` entry and no move.
- `Sync` carries the recipient's own move plus moves of entities it knew before this tick and still knows after.
- A joining player gets `Welcome`, then `Visibility` with everyone already in range; those players get a `Visibility`
  with the newcomer in the same tick.
- Cost is O(players squared) per tick; a chunk grid replaces it when player counts need it (backlog).
- Visibility can be asymmetric (A knows B while B does not know A) because of the hysteresis band; each recipient decides
  independently.

`World::digest()` hashes the whole simulation state (FNV-1a) so tests can assert that two runs with the same inputs
end in the same state.
