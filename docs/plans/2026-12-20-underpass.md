---
status: playtest
milestone: m4
depends: [2026-12-20-places-in-order.md]
updated: 2026-12-20
---
# The Line underpass: a road under the raised track, west of the junction

Status: approved by the user with the recommended options (crest 3.5 m, ramps 12 tiles a side, road both ways); steps 1 to 4 done, waiting for the user's walk and ride. The model is approved by the user (`tools/blender/cross_kit.py` `underpass`, built, uncommitted,
previews `target/shots/underpass_*.png`). What is left is raising the Line there and cutting the road through it.

## Goal
Where the solar-field road meets the Line (about x -100, y 46), the track runs on an embankment and the road passes
under it through the concrete culvert, so "the track stays raised and is crossed only at crossings or underpasses"
(places plan, 2026-12-16) is true west of the junction too.

## What the engine forces (checked in code)
- One height per tile, so a road cannot pass under track on the same tile: the **ground itself** is raised along the
  Line and the road is cut through it (`docs/design/maps.md` > Heights; a corner step over 1 m is a cliff, blocked).
- A model over one tile must stand on level ground (`shared/src/map.rs`, "stands on uneven ground"), so the 5x5 culvert
  cannot be one object over a cut. It becomes **one non-blocking tile** on the crest, drawn with its floor 3 m below its
  origin; `line_block` tiles do the blocking, as the cargo stacks do. Non-blocking objects skip the footprint check.
- The tram car rides `TileSpace.surface` plus `lift_at` (`client/scripts/tram_car.gd`); over the cut it needs the crest height.
- The river bridge starts at x -88 on water at height 0, so the track must be back on the ground by then.

## Steps
1. **Model and catalogue** (commit the model). Re-author the culvert with its floor 3 m below the origin; add
   `object.line_underpass` (one tile, non-blocking, a short placeholder examine) to `content/data/objects/line.toml`.
   Tests: `content-check --write`, `map_export -- --check`, `export_test.gd`. Docs: `design/assets.md`.
2. **Embankment and cutting. Risky** (ground, walls where a save may stand; one diff review; test that an old save on a
   now-cut tile loads onto free ground). In `the_west.tscn`: a ramp along the track from 0 to 3.5 m over 12 tiles west of the
   crest and 12 east (0.29 m a tile), a crest of 5 tiles, 3-tile side slopes, and a 3-tile-wide road flattened to 0 through
   it; `line_block` on the abutment tiles; the track's blocking rows open over the road only. Tests: `content-check`,
   `world-doctor`, `studio test --scenarios`, the old-save test, `studio godot world`.
3. **Track and tram over the span** (spike first). The 8-tile `line_track` pieces are large and cannot stand on a ramp: try
   1-tile pieces on the ramps, or stepped ground; the culvert carries its own rails and ballast over the span. Add the crest
   lift to `lift_at`. Tests: the arrival-ride tests, `::arrive` from the car, fixed shots, frame time at the span.
4. **Place and dress.** The culvert at the crest, a worn road north and south through the solar field, weeds on the banks,
   one lamp lit. Tests: `::plan` flags clear, fixed shots from the road and from the car, `studio check`. The user walks
   under it and rides over it. Docs: `world/` page for the stretch, this plan's Log, `STATUS.md`.

## Options for you
- **Crest height:** 3 m (recommended; clearance 2.4 m under a 0.6 m lintel and a lofty bank) or 2.4 m (shorter ramps, a
  squat culvert).
- **Ramp length:** 12 tiles a side (recommended) or 20 (gentler, more ground raised).
- **Where the road goes:** north to Array Halt and south to the solar-field road (recommended), or a single stub for now.

## Risks
- Raised ground can wall in wandering NPCs and the solar road's props; the grey pass finds it before art.
- Steep cut faces may look rough until wing walls and weeds hide them.
- Step 3 may need a new track piece; the spike decides before any commit.

## Out of scope (to `backlog.md`)
Further underpasses, a sound for the tram crossing over, road traffic.

## Checking
Per step `studio check --changed`; steps 2 and 3 the world smoke and full `studio check` before any push.

## Log
- 2026-12-20 Proposed after the user approved the culvert model and the tile (-100, 46).
- 2026-12-20 Approved with the recommended options. The crest is 3.5 m, not 3: heights are quarter-metre steps and the
  culvert (2.6 m clearance, 0.7 m lintel, 0.2 m ballast) is 3.5 m tall. Step 1 done: the model has its origin on the crest
  (floor 3.5 m down) and `object.line_underpass` is in the catalogue (id 289), not yet placed.
- 2026-12-20 Step 2 done (`the_west.tscn`, node `Underpass`): a ramp up 12 tiles to the crest at x -102 and one down 9 tiles
  to x -88 (a crest flatten stacked its skirt on the ramp's and made 1.5 m cliffs, so it went), 4-tile side slopes, and
  the road flattened to 0 for x -101..-99, y 40..53. The cut's cliffs block the abutment tiles, so no `line_block` was
  needed (the west track has none). The culvert stands on tile (-102, 44), whose middle is 1.75 m up the cut wall, so the
  model's origin is there. Checked: `content-check`, scenarios, `studio godot world`; a save on a now-blocked tile already
  falls back to the spawn (`unusable_saved_positions_fall_back_to_the_spawn`). Shots look right; track pieces on the
  ramp are still level 8-tile pieces (step 3).
- 2026-12-20 Step 3 done, no spike needed: `line_kit.py` builds one-tile track pieces (level, rising 1 or 2 steps), laid per
  tile from the generated heights in place of four 8-tile pieces (`underpass_track_*`, x -120..-103 and -97..-89); the
  culvert has its own rails and ballast crown; `TramCar.bed_at` lifts cars and riders to the ramp and the 3.5 m crest, and
  `lift_at` now subtracts the node's own height. Checked: `content-check`, `map_export --check`, scenarios, a `--tram` shot
  on the ramp. Not yet checked: a rider carried over the span (`::arrive` from the car).
- 2026-12-20 Step 4 done: a 3-wide gravel road from y 30 to 61 through the cut, a yard lamp at each end, eight weed tufts on the
  banks. Checked: `content-check`, `map_export --check`, `studio godot world`, shots from the road and the ramp. Not
  measured: frame time at the span, and a rider carried over it. To try: `::tele -100 40`, walk through; `::arrive` and ride in.
