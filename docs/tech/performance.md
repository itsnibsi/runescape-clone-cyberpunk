# Performance

Budget: a server tick under **50 ms** (the tick is 100 ms) at slice scale. This page is how it is measured, what was
found and where the limits are. Numbers are from a 4 vCPU Linux container (Intel Xeon 2.3 GHz, shared with other
processes, so expect a few per cent of noise), release build.

## Method
`server/src/loadtest.rs` builds the real content world, adds extra creatures and N players at seeded random open tiles
in a square around the Junction (default 120 x 120 tiles), and then drives ticks. Each tick, each player has a 10 %
chance to issue one order: 15 % say, 20 % fight (interact with a creature within 12 tiles), 15 % gather (a gatherable
object within 20 tiles), 50 % walk (a third of them running). All choices come from a SplitMix64 seeded by `--seed`,
separate from the world's own RNG. Time is read only in the driver and by `World`'s stage clock (`world::clock`,
read-only, never fed back into the simulation), so the same load always gives the same world: the report ends with
`digest` (the world's hash) and `out` (FNV-1a of every encoded outbound message in order).

Reported per tick, in microseconds (mean, p95, p99, max): the seven stage groups of `::trace stages` (input,
interaction, movement, combat, npcs, upkeep, views), the whole `World::tick`, and `encode` (serialising every outbound
message with the wire codec, as the network layer would). Also messages, bytes and pathfinds per tick.

## Run it
```
cargo run --release -p server --bin bench_tick -- [--players 1,50,200,500] [--npcs 100] [--ticks 200]
                                                  [--seed 1] [--area 120] [--activity 10] [--json]
```
`--npcs` adds to the 119 the content places. `--area` is the side of the square everyone starts in: smaller is a
denser crowd. `--activity` is the per-player per-tick chance (percent) of an order; 100 is an order-spamming crowd.
Exit code 1 if any run's p99 tick is over 50 ms. Compare two builds by their `digest` and `out` lines first: if they
differ, the builds do not do the same thing and their times are not comparable. `studio bench-route` is the
different, single-player benchmark along the route.

## Regression guard
`server/src/loadtest_tests.rs` runs in `cargo test` (a few seconds): the same load twice gives the same digest and
outbound hash; a 100-player crowd averages under 250 ms per tick in a debug build (50 ms in release; real figure 2 ms
release), and quadrupling the players over a wide area must not raise the views stage by more than 12x (linear is 4x,
the old all-pairs scan is 16x; measured 6x). The limits are loose on purpose: they catch an order of magnitude, not
a few per cent. `world::interest` has a test that the grid never misses anything within reach.

## Results (`--ticks 200`, 119 + 100 creatures, area 120, activity 10)
Mean tick in ms, then the stage that mattered. Before = commit `c664532` (harness only), after = this change.

| Players | Tick before | Tick after | p99 before | p99 after | Views before / after |
|---|---|---|---|---|---|
| 1 | 0.28 | 0.22 | 1.7 | 1.2 | 0.01 / 0.01 |
| 50 | 1.43 | 0.83 | 3.3 | 2.1 | 0.54 / 0.17 |
| 200 | 7.4 | 3.2 | 11.3 | 5.2 | 4.8 / 1.2 |
| 500 | 32.5 | 11.0 | 37.4 | 14.1 | 26.5 / 6.4 |
| 1000 (60 ticks) | 123.6 | 39.2 | 135.1 | 65.3 | 109.9 / 27.8 |
| 2000 (60 ticks) | 488.9 | 137.3 | 553.8 | 177.2 | 457.3 / 112.5 |
| 500, every player orders every tick | 78.3 | 42.7 | 93.6 | 52.8 | input 46.9 / 33.4 |

All "before" and "after" runs have identical `digest` and `out` values: the simulation and everything sent to
clients are byte for byte the same.

Per tick at 500 players: about 2 570 messages and 150 kB (1.5 MB/s) outbound; encoding them takes 0.7 ms.

## Findings
1. **Interest management was the cost, not pathfinding.** At 500 players `stage_views` took 26 of 32 ms. It scanned
   every entity for every player, cloned each player's known set, rebuilt a name-carrying entity map each tick and ran
   several map lookups per known entity per player. Now each player's candidates come from a 64-tile cell grid
   (`interest::EntityGrid`, ADR 0030), the known set is merged against them in one ordered pass, and "who changed look
   / work / ride" is a short precomputed list instead of a lookup per known entity. 4x faster at 500, same output.
2. **Pathfinding costs about 125 us a search** on this content (a flood of up to the 128 x 128 window when the target
   is far or unreachable). That is 4-5 ms of the input stage at 500 normal players. Making the window a bordered
   array so steps need no bounds checks (`FlagWindow::can_step`) cut it by roughly a quarter (input 4.7 to 3.3 ms at
   500). Reusing the search buffers between calls was tried and measured no gain, so it was not kept.
3. Everything else (NPC AI 0.2-0.9 ms, combat, movement, upkeep, encoding) is under 1 ms at 500 players.

## Scale ceiling and risks
- **~1000 players in one 120 x 120 spot is the edge**: mean 39 ms, p99 65 ms. A crowd that dense is the worst case
  (everyone sees everyone); spread-out players cost much less because the grid only visits neighbours.
- **The remaining cost of a crowd is output.** At 1000 mutually visible players a tick sends about 600 kB, at 2000
  2.3 MB (23 MB/s): the `Sync` filter (`moves` x players) and the bytes themselves, not the lookup. Beyond about 500 in
  one place the next steps are batching `Sync` per cell and a smaller radius or LOD for players (ADR 0029 "Revisit if").
- **Order spam**: 500 players ordering a walk every tick (the cap is 4 messages and one pathfind per player per tick)
  costs 43 ms, on the edge, mostly pathfinding. A per-player rate limit on pathfinds (backlog: network hardening) is
  the cheap defence; jump-point search or a smaller window for short targets is the real fix (`docs/design/pathfinding.md`).
- The benchmark has no database, sockets or scripts under load, and players do not trade, bank or make things; those
  stages are cheap per player but unmeasured at scale. Persistence is off the tick thread (ADR 0006).
- The load is one town's worth of content; a world with many more creatures raises the NPC stage linearly (about
  2 us per creature per tick today).

## Start-up (measured 2026-12-21, ADR 0031)
Spawn to `LISTENING`, three runs each: **release 160 ms, debug 1.4 s**. Content parsing in an unoptimised build is the
cost; the TCP hop is not. `studio play --fast` launches the game with the release server. Optimising dependencies in
the dev profile only got 1.4 s to 1.2 s and added a 4 minute first build, so it is not used.

## Verified independently
The numbers in the results table were re-run by the lead on the merged tree (release, same machine): 500 players mean
10.9 ms, p99 14.3 ms; 200 players 2.9 ms; digests are stable between runs.

