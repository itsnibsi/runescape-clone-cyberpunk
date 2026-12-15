---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-15
---

# Client performance for more regions and the city

Status: in progress. Step 1 (measuring) is done; the numbers are in the Log and change steps 2 and 4.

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
