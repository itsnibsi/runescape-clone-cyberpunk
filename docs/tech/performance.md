# Performance

Budget: a server tick under **50 ms** (the tick is 100 ms) at slice scale.

## Measuring
```
cargo run --release -p server --bin bench_tick -- [--players 1,50,200,500] [--npcs 100] [--ticks 200]
                                                  [--seed 1] [--area 120] [--activity 10] [--json]
```
`server/src/loadtest.rs` builds the real content world, adds `--npcs` creatures and N players in a square around the
Junction (`--area` tiles a side; smaller is a denser crowd), and drives ticks. `--activity` is the percent chance per
player per tick of a new order (say, fight, gather or walk). The load is seeded and no clock feeds the simulation, so
each report ends with a `digest` (world hash) and `out` (hash of every encoded outbound message). Compare those first: if
they differ, two builds do not do the same thing and their times are not comparable. Times are reported per stage group
(`tick-order.md`), for the whole tick and for encoding. Exit code 1 if any p99 tick is over 50 ms.

Other measures:
- `server/src/loadtest_tests.rs` (in `cargo test`): the same load gives the same hashes, a 100-player crowd stays far
  inside the budget, and the views stage does not grow quadratically with spread-out players. The limits are loose on
  purpose.
- `server/tests/tick_budget.rs`: the shipped content, standing in the market and the City and in fifty fights through the
  combat scripts. Release limits: mean 10 ms, worst 50 ms.
- `studio bench-route`: single player along Junction to Acres.

## Results
4 vCPU Linux container (Xeon 2.3 GHz, shared), release, 219 creatures, area 120, activity 10. **Measured before the
rules moved to Luau** (cuts 4 and 5 of the rework) and not re-run since.

| Players | Mean tick ms | p99 ms | Views ms |
|---|---|---|---|
| 1 | 0.22 | 1.2 | 0.01 |
| 50 | 0.83 | 2.1 | 0.17 |
| 200 | 3.2 | 5.2 | 1.2 |
| 500 | 11.0 | 14.1 | 6.4 |
| 1000 (60 ticks) | 39.2 | 65.3 | 27.8 |
| 2000 (60 ticks) | 137.3 | 177.2 | 112.5 |
| 500, every player orders every tick | 42.7 | 52.8 | input 33.4 |

At 500 players: about 2 570 messages and 150 kB a tick outbound; encoding takes 0.7 ms.

One player beside 644 creatures, with the rules in Luau (2026-12-23, the user's PC, release, area 120): mean 1.4 ms, p99 5.7 ms;
50 players 2.4 ms, 200 players 6.9 ms. Before a walker asked about one tile instead of listing everybody's, the same run took
2.7, 3.7 and 7.9 ms.

Fifty fights with scripted combat (2026-12-21, test profile, 318 creatures): mean 8.1 ms, worst 29.4 ms, no script
resume deferred.

## Where the limits are
- **About 1000 players in one 120 x 120 spot is the edge.** Everyone sees everyone, so the cost is output (`Sync`
  filtering and bytes: 600 kB a tick at 1000, 2.3 MB at 2000). The next steps would be batching `Sync` per cell and a
  smaller radius or less detail for players.
- **Interest management** uses a cell grid (ADR 0030); a scan of everyone for everyone was 26 of 32 ms at 500.
- **Pathfinding** is about 125 us a search and dominates under order spam. A per-player limit on pathfinds (backlog:
  network hardening) is the cheap defence; jump-point search or a smaller window for short targets the real fix
  (`docs/design/pathfinding.md`).
- **Scripts** have a 4 ms budget a tick; resumes over it wait for the next.
- Unmeasured at scale: database, sockets, trading, banking, making. Persistence is off the tick thread (ADR 0006).

## The client (2026-12-23)
GTX 1070, 1080p, the user's settings, settled scene: Brakeman's Cross 13 ms, the market 12, Pleasant Acres 9. **The cost is a
pixel's, not geometry**: hiding everything past 60 m, thinning small props or shortening shadows gained little, so billboards and
far models are not worth making yet. Halving the pixels gains 3 to 6 ms.
- The ground shader reads only the coverings that lie at a pixel: 0.3 to 0.9 ms, same picture.
- Reflections in puddles take 64 steps, not 128: 0.3 to 0.6 ms, same picture.
- Tried and dropped: fading the finest grain of `nk_main` with distance (no gain that repeats); levels of detail on merged meshes.
- The first seconds in a place run slower (15 to 23 ms at the Cross) while it is still being built.

## Start-up (2026-12-21, ADR 0031)
Spawn to `LISTENING`: release 160 ms, debug 1.4 s, almost all content parsing. `studio play --fast` uses the release
server. The debug figure predates the current dev profile (dependencies at opt-level 3, ours at 1), which was added for
test speed; start-up has not been re-timed under it.
