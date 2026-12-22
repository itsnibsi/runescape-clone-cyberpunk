---
status: approved
milestone: m4
depends: []
updated: 2026-12-22
---

# Client performance for more regions and the city

Status: parked 2026-12-22 for the interface plan. Steps 1 to 5 are built (per-square budgets included); landings measure at or near the 33 ms budget; step 6 is ADR 0028.

## Goal
Squares build without visible hitches and a dense square stays at 60 fps on a GTX 1070 at 1080p, so more regions and
a city can be added without a rework. Numbers from `studio godot route` (2026-12-15): arrival frames 135 ms (Junction),
414 ms (Cokeworks), 197 ms (Acres); walking between squares 26-37 ms; Junction idles at 18 ms with 2659 draw calls.
Targets: no frame over 33 ms on arrival or walking, idle under 16.6 ms, and a draw-call budget per square that
`map_export --check` enforces.

## Steps
1. **Find where the time goes** (no behaviour change). Add per-step timing by kind (ground, water, each object model,
   first use of a model) to the route profile, and a draw-call/light/shadow-caster count per square. Output into
   `route_client.json`. Test: a unit test of the judging code in `route_client.rs`. Docs: `commands.md`.
2. **Spikes.** Step 1 shows no single build step over 18 ms; arrival frames are the teleport building its whole 3x3 at
   once (up to ~440 ms), and walking spikes are `attach` and `free` of a whole square (up to 18 ms) plus big `land` and
   `water` steps (6 to 11 ms). So: build the 3x3 over several frames behind a short load veil on teleport, free a stale
   square in slices (children a few at a time), split `land` and `water` into smaller pieces, and warm models in `Models`.
   Keep ADR 0017's rule: main thread, sliced. Check: `studio godot route`, `studio godot world`. Docs: amend ADR 0017.
3. **Draw calls.** `MultiMesh` for repeated props that carry no click target (trees, tufts, fence, lamp poles), merged
   per square and model; clickable objects keep their own node (targets, cutaway and `cleared_by` must still work).
   Check: `studio godot world`, a click-and-examine pass in play. Docs: `docs/design/maps.md` (Size / Look).
4. **Shadows, then lights.** All 6850 meshes cast shadows and lights are only 21, so: stop small props, ground and
   water casting, and cull and cap lamp lights as a second thing. Check: route numbers, a night screenshot (`studio godot shot`) before and after. Docs: `maps.md`.
5. **Budgets in the tools.** `map_export --check` reports triangles, draw calls and lights per square against limits
   chosen from steps 2-4, so a city square that is too heavy fails before it is played. Tests: the check's unit tests.
   Docs: `maps.md`, `commands.md`.
6. **Streaming readiness (decision only).** With the measured numbers, write an ADR on whether the 3x3 ring plus
   `load_threaded_request` is needed for the city or whether sliced building is enough. No code.

## Risks
- A visual regression from batching (lighting, shadows, picking). Compare before and after screenshots per step.
- ADR 0017 rules out worker threads (headless corruption); step 6 revisits it only with evidence.
- Numbers are on one GPU. A release build measurement (backlog) comes before the final budgets are fixed.

## Out of scope (stays in `backlog.md`)
Baked lighting, new look work (dust, clouds), the full streaming ring unless step 6 says so, moving vertex work to Rust.

## Checking
`studio godot route` before and after each step; `studio godot world` and `scripts`; `studio check --changed`.
No saves, items or protocol are touched, so no separate diff review is needed.

## Log
- 2026-12-15 step 1: `route` now lists step cost by kind and renderer counts per stop. Baseline: Junction 2652 draw calls, 6850 meshes (all shadow casters), 21 lights, 17992 nodes; Cokeworks arrival 413 ms; worst steps attach 13.7 ms, free 17.8 ms, water 11.5 ms.
- 2026-12-15 step 2: teleport builds only your own square at once, the rest over frames; stale squares freed in chunks. Arrival: Cokeworks 413 to ~125 ms, Acres 194 to ~85 ms, free at most 4.7 ms. Hidden-in-tree squares tried and reverted (+3 ms idle).
- 2026-12-15 steps 3 and 4: unnamed plain models batched in `MultiMesh`, other multi-part models merged, small props and ground/water cast no shadow. Junction meshes 6850 to 1349, nodes 17992 to 7766, idle avg 17.5 to 9.9 ms, Cokeworks idle 9.3 to 6.8 ms; all idle p99 within 16.67 ms. Lights are 21 at most, so culling them is left out. Left: arrival still 60 to 125 ms (own square built at once; `land` and `water` steps 6 to 15 ms), world smoke flaked once on an NPC count (`::spawn` +3 for +2).
- 2026-12-15 slicing: ground and water are queues of pieces (`land` x3, `water` x3 a square). Worst steps: land 3.5 ms (was 12), water 5 ms (was 15), objects 0.4 ms, attach 7 to 18 ms, first-use model 3 to 12 ms. Idle avg 5.5 to 9.8 ms, walking max 16.5 (Junction), 20.8, 32, 25.9 ms. Arrival max 60 / 117 / 26 / 82 ms: the square you land on is still built at once. User played it: tufts and clicking fine.
- 2026-12-15 step 6 done as ADR 0028: no streaming ring yet.
- 2026-12-16 step 5: `map_export --check` fails a square over 45 lights, 500k triangles or 1500 objects (heaviest today 22 / 253k / 858); `--report` prints every square. Draw calls are left to `studio godot route`, since batching decides them at runtime.
- 2026-12-16 Squares that come into view after a jump attach two frames apart. Junction landing: frames over 33 ms 5 → 2, worst 51 → 42 ms; a four-frame gap measured no better.
- 2026-12-16 Squares also go into the tree 120 children a frame (click targets once whole). Worst landing frames 21 to 35 ms, one frame over 33 in six jumps.
- 2026-12-16 Stutter in Brakeman's Cross: lamp shadows searched the whole scene for lights every 0.7 s (6.8 ms in one frame, now 0.4). Soft sun shadows cost ~5 ms GPU at Junction, other effects about 1 ms or less. Batching the town's `town_piece` models was tried and dropped: 810 to 755 meshes, no real change in draw calls.
- 2026-12-22: parked to make room for the interface plan.
