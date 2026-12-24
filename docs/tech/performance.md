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
2026-12-24, the user's Windows machine, release, scripted rules, activity 10, quiet otherwise. Before is `192d2a1`, with the same
hashes. 644 creatures in 120 x 120 tiles, 100 ticks:

| Players | Mean tick ms, before | now | p99, before | now | Views now |
|---|---|---|---|---|---|
| 1 | 2.8 | 1.1 | 12 | 4.8 | 0.05 |
| 200 | | 4.3 | | 9.5 | 1.1 |
| 500 | 19.9 | 11.0 | 33 | 23 | 4.5 |
| 1000 | 52.3 | 28.6 | 66 | 38 | 16.1 |

With `--online` (sight shrinks in a crowd), 60 ticks:

| Players | Where | Mean ms | p99 ms | Bytes a tick |
|---|---|---|---|---|
| 1000 | one 120 x 120 spot | 28.8 | 36 | 299 kB (577 kB without) |
| 2000 | one 120 x 120 spot | **75.8** | **85** | 603 kB |
| 1000 | 1200 x 1200, 5544 creatures | 24.2 | 34 | 72 kB |
| 2000 | 1200 x 1200, 5544 creatures | **54.6** | **67** | 262 kB |

So **one process holds about 1000 players**; 2000 is over the budget however they stand. This measures the tick alone: no
sockets, TLS or database.

What made the difference: neighbours noted in a bitmap instead of sorted lists, who a player knows as a sorted list instead of a
tree, creatures looked up by place, and distance checked before the scripted combat level. Tried and taken out: creatures resting
while nobody is near (ADR 0036).

Fifty fights with scripted combat (2026-12-21, test profile, 318 creatures): mean 8.1 ms, worst 29.4 ms, no script
resume deferred.

## Where the limits are
- **A crowd costs what is shown of it.** The sight limit halves the bytes at 1000, but finding who is near still goes through everyone. The
  next steps: views on several threads (they only read the world), then regions in processes of their own.
- **Interest management** uses a cell grid (ADR 0030); a scan of everyone for everyone was 26 of 32 ms at 500.
- **Pathfinding** is about 125 us a search and dominates under order spam. A per-player limit on pathfinds (backlog:
  network hardening) is the cheap defence; jump-point search or a smaller window for short targets the real fix
  (`docs/design/pathfinding.md`).
- **Scripts** have a 4 ms budget a tick; resumes over it wait for the next.
- Unmeasured at scale: database, sockets, trading, banking, making. Persistence is off the tick thread (ADR 0006).

## Start-up (2026-12-21, ADR 0031)
Spawn to `LISTENING`: release 160 ms, debug 1.4 s, almost all content parsing. `studio play --fast` uses the release
server. The debug figure predates the current dev profile (dependencies at opt-level 3, ours at 1), which was added for
test speed; start-up has not been re-timed under it.
