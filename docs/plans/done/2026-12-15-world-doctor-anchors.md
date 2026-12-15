---
status: done
milestone: m3
depends: []
updated: 2026-12-15
---
# Jig 4a, slice 2: authored anchors and `studio world-doctor`

Status: Approved by you (2026-12-15), in progress. Narrows [the 4a plan](2026-12-14-worldsmith-anchors-and-doctor.md) to what can be built and checked
without the editor; its Jig World tab and click-to-focus come last. Slice 1 (reachability, `RB-CONTENT-014`) is built.
The 4b plan (hierarchy dock, height and chunk layers, client-frame profiler) follows once this lands, as its own plan.

## Goal
Name the places the game and the tools keep needing, and find structural map mistakes with one command, in CI, before a
playtest finds them.

## Steps (one commit each)
1. **Anchors as content.** `content/data/core/anchors.toml`: key (`anchor.junction.bank`), tile, level, one-line note.
   Replaces the hard-coded `PLACES` in `shared/src/commands.rs` (the short names `junction`, `acres`, `arena`... stay as
   aliases of anchors). `::tele <anchor|alias|mark>`, `--at=`, the help window's place buttons and Scenario Runner
   `at:` read them. Content keys get locked ids only if something saves them (nothing does yet, so none).
   Tests first: every anchor is a standable tile; aliases resolve; a mark still wins a clash (as built). `content-check`
   gains the anchor schema (taplo) and `RB-CONTENT` checks for duplicate or unstandable anchors. Docs: `maps.md`, `godot-tools.md`.
2. **World Doctor core.** `studio world-doctor [--json]` over the real maps, new `RB-WORLD-NNN` codes (ADR 0022 scheme),
   one function per check in `tools/content-check/src/world.rs` (split into `world/` files). Checks, in this order:
   - NPC spawn or route tile on solid collision, or off the ground (`.` surface);
   - every interactable object and NPC has a free approach tile (slice 1 only checks it is touched by a reached tile);
   - every anchor and quest destination reachable (levels joined by stairs and ladders, which slice 1 skips);
   - walkable tiles with no ground, and height steps a player cannot climb;
   - Line stations: the board has a rail tile near it, the platform tile is reachable.
   Tests first on small broken fixture squares built in the test (blocked entrance, NPC in a wall, stranded ladder,
   board with no rail). Passes on all committed squares; if the real maps trip a check, I list the finds and fix the
   map or the check, never silence it.
3. **CI and `studio check`.** `world-doctor` joins `studio check` and the CI set; `RB-CONTENT-014` becomes its first check.
4. **Jig World tab.** Lists the diagnostics (reusing the Trace tab's list), click focuses the tile in the editor
   viewport (`map_export` already has the tile-to-node mapping). Editor smoke via `studio godot plugin`.
   Needs your play check; this is the only step that does.

## Risks
- Stairs and ladders across levels are the one real unknown: scripts do the moving (`move_to`), so the doctor must read
  them from content, not guess. If that proves messy, step 2 ships without cross-level reachability and says so.
- Moving `PLACES` touches client, server and tools at once: done in one commit, with the old names kept as aliases.

## Out of scope (backlog)
Multi-square streaming timings, chunk-state layers, the hierarchy dock, templates by name: all 4b. A map-wide
"walkable solids" check on models needs model bounds we do not export.

## Checking
`studio check`, the new Rust tests, `studio world-doctor` on `content/maps/`, `studio godot plugin` for step 4.
- 2026-12-15: step 1 built: `shared::anchors` (embedded `content/anchors.toml`, ADR 0027), 16 anchors incl. banks, clinic and the three boards; `PLACES` gone; `::tele`, `--at=`, help buttons, `bench-route` and scenario `start.at` use it; `content-check` checks each anchor (blocked, cut off, `isolated`). Taplo schema for the file skipped: `parse` already rejects bad keys, fields and duplicates.
- 2026-12-15: steps 2 and 3 built: `studio world-doctor` (`content-check --world`), reachability across levels (`shared::climb` mirrors `climbing.luau`; a server test runs the script on every kind and turn), wall-aware approach, `RB-WORLD-001` for broken climbs; the same checks run in `content-check`, so CI has them. The real maps are clean: 109,974 tiles on levels -1, 0, 1. Dropped as already enforced by the map loader: NPC on a wall, off-ground tiles, height steps, station boards. Step 4 (Jig World tab) next.
- 2026-12-15: step 4 built, waiting for your play check: Jig **World** tab (`addons/jig/world_tab.gd`, `world_model.gd` tested in `model_test.gd`). Diagnostics now carry `tile`. Selecting a row opens the area scene and selects the node; it does not move the 3D camera (no editor API), so you press `F`. Indexing a scene takes ~0.1 s (junction, 734 keyed nodes); only the lookup was run headless, the click-through needs your editor.
- 2026-12-15: your play check showed the tab judging stale maps (the doctor reads `content/maps/`). Fix: Run saves the scenes and exports when they differ; saving an area scene now exports on its own (`map_export/auto_export` editor setting, ~2 s); the exporter skips files that did not change. `studio godot plugin` could not run while your editor holds `~client_ext.dll`.
- 2026-12-15: you confirmed the World tab play check (after the stale-maps fix). Done.
