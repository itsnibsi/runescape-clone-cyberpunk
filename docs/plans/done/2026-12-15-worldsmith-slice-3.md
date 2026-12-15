---
status: done
milestone: m3
depends: [2026-12-14-worldsmith-editor-and-profiler.md]
updated: 2026-12-15
---
# Worldsmith slice 3: hierarchy dock, client-frame profiler, starter templates

Status: Done and signed off in the editor (2026-12-15). Slices 1 and 2 are done. This finishes item 10 of `m3-jig.md`; the parent plan's outline is the scope.
Goal: find and select anything in a square by name, measure the client half of the route budget (16.67 ms frame), and
ship a starter set of placement templates so the palette is not empty.

## Steps
1. **Hierarchy model (pure logic).** `palette/hierarchy.gd`: from a square's data (`ContentLibrary.square` plus the
   map's placed objects), build groups Terrain, Buildings, Props, NPCs, Interactables, Spawns, Navigation, with a
   text filter on key, name and group. No editor classes, so it tests headless.
   Tests first in `export_test.gd`: grouping, filter, empty filter, unknown key goes to Props. Docs: none yet.
2. **Hierarchy dock.** A searchable `Tree` dock in `map_export`: click selects the object in the 3D view and frames
   it; multi-select (ctrl/shift) feeds the existing Erase and template capture; a category checkbox row hides groups
   in the dock only (no scene change). Never writes anything itself; edits still go through `Ops` and undo.
   Tests: the load test plus a headless selection-to-ops check. Check by screenshot with `studio godot world`.
   Docs: `system-map.md`, `godot-tools.md`.
3. **Client-frame profiler.** `studio godot route` runs the same Junction to Acres route in the Godot client with
   `--wait/--seed`, sampling per frame: frame time, worst frame, draw calls, objects, memory, chunk load time (from
   `Performance` monitors and `world_view.gd` timers). It writes a JSON trace next to the server one and prints
   pass/fail against 16.67 ms (p99) and a worst-frame limit. A thin `--json` merge in `studio bench-route` reports
   both clocks together. The editor run is the real number: numbers measured headless are labelled as such.
   Tests: the report maths (p99, worst, pass/fail) is pure and unit tested in Rust; the Godot sampler is checked by
   one run that must produce a trace. Docs: `commands.md`, `quality.md` budget line, the parent plan's Log.
4. **Starter templates.** Add rename and delete to the template list, then capture a first set from rectangles of
   existing squares, driven by a small list in a file (so it is repeatable): cookfire, workbench, general store,
   bank, clinic, tram platform. Salvage yard, fishing spot and enemy encounter need your eye and stay for you to
   capture. Templates are only the arrangement JSON in `areas/templates/`; `content/maps/*.toml` stays the source.
   Tests: capture, stamp and rename round trip in `export_test.gd`; `cargo run -p content-check` stays green.

## Decisions for you
- Step 4 picks the rectangles for me to capture. Recommendation: I propose the six rectangles in the plan's Log with
  a screenshot each, and you veto before anything is saved. Alternative: you capture all of them in the editor.
- Profiler pass limit: recommend p99 at or under 16.67 ms and no single frame above 50 ms. Tell me if you want it
  looser while art is unfinished.

## Risks
- Client numbers vary by machine. The release-gate figure comes from your F5 run, not mine (see memory note); mine
  only catch large regressions.
- Hierarchy on a big square could be slow to build. Build the tree once on open and on edit, never per frame.
- None of this touches saves, items, economy or protocol, so no extra review beyond `studio check`.

## Out of scope (to `backlog.md`)
Drag-reordering in the hierarchy, a streaming-timings overlay panel, cross-square copy and paste, templates with
terrain or NPC spawns.

## Checking
`studio check --changed` per step; `studio godot world` screenshot for step 2; one `studio godot route` run and
`studio bench-route --json` for step 3.

## Log
- 2026-12-15: approved with both recommendations. Step 1 done: `palette/hierarchy.gd` (group, collect, filter) tested in `export_test.gd`. One earlier headless run failed movement and shaping, then passed three times in a row; not reproduced.
- 2026-12-15: step 2 built: `palette/hierarchy_dock.gd` (search, group checkboxes, multi-select, delete selected, keep selection as template), `Ops.remove_undoable` shared with Erase. Plugin loads and scripts check; the dock was not clicked through headless. Deviation from the plan: selecting does not move the 3D camera (no editor API for it).
- 2026-12-15: step 3 built: `studio godot route`, `route_profile.gd`, `route_client.rs` (maths tested in Rust), `bench-route --both`. First run on my machine: all four stops are over budget on arrival (135-414 ms) and Junction idles at 18 ms; filed in backlog. Fixed on the way: the height overlay raised an engine error on flat ground. Not done: `quality.md` has no frame budget line to update.
- 2026-12-15: step 4 code built: `Templates.rename/remove/capture_all` (tested), dock Rename and Delete buttons, `starters.gd` plus `starter_templates.json` (six rectangles in square 0,0). Not yet run: waiting for your veto of the rectangles, with a screenshot each in `target/starters/`.
- 2026-12-15: starters approved and captured (`STARTERS_OK:6`). Fixes after your trial: rows now sync the editor selection once the tree has settled (stale selection), Frame button and double-click send the 3D view its Focus on Selection key (untested in a live editor). Signal tower selection box: not diagnosed, see STATUS.
- 2026-12-15: playtest approved. The relay mast selection box was left as is (you waved it off); no light is involved.
