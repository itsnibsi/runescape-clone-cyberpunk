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

Realm (stage 5, gate + one region process per `content/regions.toml` entry):
```
cargo run --release -p server --bin bench_realm -- [--players 3000] [--npcs 100] [--ticks 200] [--seed 1] [--activity 10] [--smoke] [--processes] [--socketed] [--duration 20] [--json]
```
`bench_realm` splits `--players` evenly across configured regions, runs a per-region tick benchmark (same load model as
`bench_tick`, each region's crowd centred on the anchor nearest the centre of its ground map squares - a real place
with real ground to stand on) and reports per-region p99. `--smoke` also boots the realm runner to confirm the
gate/region wiring starts and stops cleanly; with `--processes` the regions are real `region` child processes beside
the bench binary, not in-process tasks. `--socketed` drives real TCP bot connections through the gate (handshake, login,
then idle/walk) into the realm; combine with `--processes` for the separate-process path. The p99 numbers below are the
per-region in-process load model; the socketed mode reports connection/login survival, not per-region tick p99. The
runner is wired into the server CLI as `--realm` (online/TLS/access/db-lock honoured; the gate spawns the regions).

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

Realm stage 5 skeleton (2026-12-25, debug, this machine, 3 regions west/mid/east, 50 players + 30 NPCs per region, 30 ticks,
`--smoke`): gate + 3 region bridges started and stopped cleanly; per-region p99 tick 6.7-6.9 ms (debug, not budget-comparable).

3000-bot release run (2026-12-26, this machine, `--players 3000 --ticks 200`, 1000 players + 100 NPCs per region,
activity 10): **the 50 ms goal is met** — west (centre -225,46) mean 24.2 ms / p99 38.8 ms, mid (473,22) 23.3 / 44.6,
east (1004,46) 27.3 / 36.5 (digests `b9ba8f8c00b74d49`, `91c4965ae1b2bc99`, `9a5acf9a3b553bdc`; ~8.2-8.4k messages
and ~650 kB a tick per region). p99 varies run to run on this machine (east has read 36-49 ms across runs; means are
steady at 23-27 ms), so the margin is real but not wide. The first run of this bench centred west/east on their region
rectangles' midpoints, which fall in empty map margins: every bot failed to find an open tile and stacked on the centre
tile (22k messages a tick, p99 ~57 ms) — that measured the bench, not a realm, and is superseded by the centres above.
Same day, one process with 1000 players at the Junction (`bench_tick`, 704 NPCs) measured mean ~28-30 ms with views
the largest stage (~15 ms mean) — splitting 3000 bots three ways still puts ~1000 in each region's crowd.

Separate region processes (2026-12-26, debug, this machine): `server --realm` boots the gate with `region` child
processes for west/mid/east (each printing its `LISTENING` line, gate LISTENING after), a client can sign in, walk and
log out through the gate with the save landing in the gate's database (`server/tests/realm_gate.rs`), killing the gate
process leaves no orphaned regions and no panics, and `bench_realm --smoke --processes` starts/stops all three cleanly.
A dead region process is restarted at the same address and the gate redials it (drops that region's sessions with
`Disconnect(ServerShutdown)`; a fresh sign-in reaches the restarted process, `server/tests/realm_gate.rs`).

Socketed through the gate into separate processes (2026-12-26, release, this machine): `bench_realm --socketed
--processes --players 3000 --duration 20` started the gate + 3 `region` child processes and drove 3000 real TCP
connections through the gate (handshake/login/walk). First run (before login routing): 3000 connected, 1829 welcomed,
1171 failed to complete login within 30s, all landed in the home region (gate admitted to home), which logged
300-420 ms ticks at ~3000 players - over budget, but the 50 ms bar was established at 1000/region.

After gate login routing by saved position and pre-seeded spread bot saves: 3000 connected, 3000 welcomed, 0 failed,
0 disconnected during the 20s hold, spread 1000/region (west/mid/east). Each region's tick ran at ~1000 players but
exceeded the 50 ms budget on this real-IO path (separate processes + gate forwarding + real protocol encode/decode;
ticks observed in the ~55-340 ms range under load on this machine). This proves the socketed gate -> separate-process
path works end-to-end and spreads across regions; the 50 ms p99 bar remains met only by the in-process load-model
measurement, not by this real-IO path.

Not measured: a real-network/untended run, or p99 collected inside the separate region processes during a socketed run.

What changed for this run (all with identical outbound messages — every digest and out-hash above and on `bench_tick`
is unchanged from before): the interest grid is a sorted cell directory at 32-tile cells instead of a per-tick hash
map at 64-tile cells (a search scans about half the tiles, no hashing or growth); known-and-near pairs skip a distance
check the grid already settled; looks/work/ride state is plain id-ordered lists instead of three per-tick trees; who
gets whose `Sync` is a merge of two sorted runs into a bitmap instead of a known-set search per move per player; and
pathfinding reuses its parent/depth/queue/window buffers (some 200 KB a search) instead of allocating them per search.

One player beside 644 creatures, with the rules in Luau (2026-12-23, the user's PC, release, area 120): mean 1.4 ms, p99 5.7 ms;
50 players 2.4 ms, 200 players 6.9 ms. Before a walker asked about one tile instead of listing everybody's, the same run took
2.7, 3.7 and 7.9 ms.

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

## The client (2026-12-23)
GTX 1070, 1080p, the user's settings, settled scene: Brakeman's Cross 13 ms, the market 12, Pleasant Acres 9. **The cost is a
pixel's, not geometry**: hiding everything past 60 m, thinning small props or shortening shadows gained little, so billboards and
far models are not worth making yet. Halving the pixels gains 3 to 6 ms.
- The ground shader reads only the coverings that lie at a pixel: 0.3 to 0.9 ms, same picture.
- Reflections in puddles take 64 steps, not 128: 0.3 to 0.6 ms, same picture.
- Tried and dropped: fading the finest grain of `nk_main` with distance (no gain that repeats); levels of detail on merged meshes; Greenhouse Seven's leaves as stamps
  (a MultiMesh of the same triangles: 6 more draws, the same GPU time, 2026-12-24).
- The first seconds in a place run slower (15 to 23 ms at the Cross) while it is still being built.

## Start-up (2026-12-21, ADR 0031)
Spawn to `LISTENING`: release 160 ms, debug 1.4 s, almost all content parsing. `studio play --fast` uses the release
server. The debug figure predates the current dev profile (dependencies at opt-level 3, ours at 1), which was added for
test speed; start-up has not been re-timed under it.
