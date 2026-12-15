---
status: done
milestone: m3
depends: [2026-12-14-worldsmith-editor-and-profiler.md]
updated: 2026-12-15
---
# Jig 4b, slice 2: a better map palette, doctor markers, debug layers

Status: Done and signed off by you (2026-12-15). The first half of [the 4b plan](2026-12-14-worldsmith-editor-and-profiler.md), reordered after your play
check of the World tab: removing a walled-in object was slow, and the palette has no way to erase or to show what the
doctor found. The hierarchy dock and the client-frame profiler stay for a third slice.

## Goal
Build, find a mistake and fix it without leaving the 3D view.

## Steps (one commit each; the editor ones need your play check, so each says what to try)
1. **Mode toolbar.** Replace the mode dropdown in `palette/dock.gd` with a row of toggle buttons (Select, Place, Wall,
   Ground, Erase, Capture, Stamp), the active one lit, a tooltip with its key. (Dropped by you: no mode keys.) Keys were on the number row, checked against
   Godot's own 3D shortcuts (`Q W E R` are taken; the palette keeps `R` to turn). `Esc` still returns to Select.
   Tests: the mode and key table in `export_test.gd`. Docs: `maps.md` palette table.
2. **Erase mode.** Click removes the placed piece, wall or item under the cursor; dragging a rectangle removes every
   piece inside it. One undo step per click or drag, so `Ctrl+Z` brings it back. Never touches `PlayerSpawn` or an
   area root. Logic in `palette/ops.gd` (pure, like `objects_in`), tested in `export_test.gd`: what a rectangle takes,
   what it leaves, undo. Try: erase the walls round the vending machine in one drag, then undo.
3. **Doctor markers.** After the World tab runs, each finding with a tile gets a red marker in the open area scene's
   3D view (a gizmo, not a node: nothing saved, nothing exported); they clear when you re-run or close the tab.
   Selecting a row still selects the node. Pure part (rows to tiles to markers) in `world_model.gd`, tested in `model_test.gd`.
4. **Debug layers.** `terrain height` and `chunk state` overlays added to `dev_overlays.gd` and its toggle list, shown by
   `::show height|chunks` in the game. Chunk state is the 3 x 3 square streaming around you: which squares are loaded.
   Try: `::show height` on the hill; `::show chunks` while walking east.

## Risks
- Editor input: the toolbar keys and a drag-erase must not fight Godot's own selection. If a key clashes, the buttons
  still work and I drop that key.
- Markers draw with an editor 3D gizmo plugin; if that proves fragile in 4.8, fall back to a temporary node under the
  scene root that is never saved (and say so).

## Out of scope (next slice, or backlog)
Searchable hierarchy dock, the client-frame half of the profiler, named templates (bank, clinic...: you capture them),
moving the editor camera to a finding (no editor API).

## Checking
`studio check`, `export_test.gd`, `model_test.gd`, `studio godot plugin` (with your editor closed: it holds
`~client_ext.dll`), and your play check of steps 1 to 3 in the editor.

## Log
- 2026-12-15: step 1 (mode toolbar, keys 1-7) built; export_test and plugin check pass; needs your play check in the editor.
- 2026-12-15: mode keys dropped at your request; step 2 (Erase, `ops.erasable_*`) built, export_test passes. Plugin check not run: your editor holds `~client_ext.dll`.
- 2026-12-15: Erase click now picks by ray against piece boxes with a red highlight (drag highlights everything in the rectangle); replaces the nearest-edge rule. export_test passes; needs your play check.
- 2026-12-15: Erase hover tooltip ("Erase: <piece>", "Erase: N pieces"); light bounds fixed.
- 2026-12-15: step 3 built: `WorldModel.markers` (tested in model_test), `world_gizmo.gd` gizmo plugin on the area root, `Clear markers` button. `studio godot plugin` not run (editor open); needs your play check.
- 2026-12-15: step 4 built: `::show height` (tile tint by ground height) and `::show chunks` (5x5 squares by streaming state, `MapView.square_states()`); world smoke passes with both drawn. Needs your look in the game.
- 2026-12-15: height overlay now has contour lines (0.5 m) and a rainbow ramp; chunk overlay writes each square's x, y on the ground. World smoke passes.
- 2026-12-15: signed off in play (Erase, markers, overlays); height colours moved to a fixed scale and chunk labels draw over terrain at your request. Moved to done/.
