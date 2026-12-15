---
status: done
milestone: m3
depends: [2026-12-14-worldsmith-anchors-and-doctor.md]
updated: 2026-12-15
---
# Jig 4b: Worldsmith — editor hierarchy, templates, and route profiler

Status: Approved by you ("10 and 11", 2026-12-15). Slice 1 built: server-side `studio bench-route`. Not yet: hierarchy dock, templates, the extra debug layers, the client-frame half of the profiler.
Goal: streamline area authoring on top of `client/addons/map_export/` and give Worldsmith a dedicated dual-clock profiler (16.67 ms client frame vs 100 ms server tick) automating the East-along-the-Line performance budget.

## Scope
- **World viewport hierarchy & authoring conveniences (extending `map_export` inside Jig `World` tab):**
  - Searchable region/square hierarchy (`Junction`, `Cokeworks`, `Pleasant Acres` grouped by Terrain, Buildings, Props, NPCs, Interactables, Spawns, Navigation).
  - Multi-select, copy/paste object arrangements, category filters, undo/redo integration, and reusable **placement templates** (salvage yard, fishing spot, cookfire, workbench, general store, bank, clinic, tram platform, enemy encounter).
  - Never replace `content/maps/*.toml` or `map_export`'s single source of truth.
- **Unified visual debug layers:**
  - Expose existing overlays (`grid`, `collision`, `path`, `ids`, `interest`) plus new layers (`terrain height`, `spawn & aggro/leash radius`, `chunk state`, `streaming timings`) from one toggle panel in both the editor and dev client (`dev_overlays.gd`).
- **Dual-clock World Performance Profiler (`studio bench-route`):**
  - Track **Client frame budget (`<= 16.67 ms` at 60 FPS)** separately from **Server tick budget (`<= 50 ms` inside the 100 ms tick)**, recording chunk gen/load time, active objects, collision/nav build cost, draw calls, memory, and worst frame time.
  - Ship the repeatable **Junction-to-Pleasant-Acres benchmark** (walking/running + tram + 3×3 square streaming) outputting a structured trace + pass/fail budget report.

## Tests and checking
- Editor smoke check verifying hierarchy, overlay toggles, and template placement work cleanly with `map_export`.
- Automated run of `studio bench-route junction_to_acres` producing a JSON summary and trace without errors.
- 2026-12-15: slice 1: `bench_route` bin and `studio bench-route`. Junction, Cokeworks, Highway, Acres: worst tick 3.7 ms in release, budget 50 ms. Client frame times need your editor and are not measured.
- 2026-12-15: `::show spawns` overlay (home, wander, leash; `ContentLibrary.square` now lists `npcs`). Checked in a screenshot at the dog pen. Terrain height and chunk-state layers, the hierarchy dock and templates remain.
- 2026-12-15: placement templates (capture a rectangle, stamp it turned) in the palette dock: `palette/templates.gd`, `Ops.objects_in`/`new_placed`; pure logic tested in `export_test.gd`, dock and tool wiring only load-tested. Named built-in templates (bank, clinic...) are left for you to capture in the editor.
- 2026-12-15: slice 2 (palette toolbar, Erase, doctor markers, height and chunk overlays) done, `done/2026-12-15-worldsmith-palette-and-layers.md`. Left: hierarchy dock, client-frame profiler, named templates.
- 2026-12-15: slice 3 steps 1-3 (hierarchy dock, client-frame profiler) built, see `2026-12-15-worldsmith-slice-3.md`.
- 2026-12-15: finished with slice 3 (`done/2026-12-15-worldsmith-slice-3.md`), signed off. Not built, parked in the slice 3 plan: streaming-timings overlay, drag-reordering, cross-square paste.
