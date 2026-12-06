# Tick order

Code: `server/src/world/mod.rs` (`World::tick`). One tick = 600 ms (`shared::constants::TICK_MS`). Everything inside a
tick is deterministic for a given input list and world state: players are processed in `PlayerId` order, containers
are ordered (`BTreeMap`), and there is no wall clock and no RNG in the world yet.

| # | Stage | Status | Notes |
|---|---|---|---|
| 1 | Input queue | **implemented** | Drained `Join` / `Intent` / `Leave` in arrival order. At most 8 messages per connection are handled per tick (`max_intents_per_player_per_tick`); the rest are dropped. `WalkTo` records the latest target per player and one pathfind per player runs after the queue. The target plane always comes from the server |
| 2 | Scripts and timers | planned | Luau handlers, timers, queued script resumes |
| 3 | Movement | **implemented** | Each player consumes 1 tile (walk) or 2 (run) of its path; the first step happens in the same tick the intent arrived |
| 4 | Combat | planned | |
| 5 | NPC AI | planned | |
| 6 | World updates | planned | Respawns, ground-item timers, object changes |
| 7 | Persistence flush scheduling | planned | |
| 8 | Outbound sync | **implemented** | `Sync { tick, moves }` to every connected player when anything moved. Interest filtering arrives with step 4 |

`World::tick(inputs) -> Vec<Outbound>` is pure and synchronous. The tick thread (`server/src/tick.rs`, planned in
`docs/plans/2026-12-06-server-tick-loop.md`) feeds it the drained network events and routes the result.

`World::digest()` hashes the whole simulation state (FNV-1a) so tests can assert that two runs with the same inputs
end in the same state.
