---
status: proposed
milestone: m4
depends: [2026-12-21-editor-suite.md]
updated: 2026-12-21
---
# Editor piece 1: the in-game editor spine, with TOML as the map source

Status: paused 2026-12-21 at the end of step 2 (done). Steps 3 to 7 resume after the rework (`2026-12-21-rework.md`) settles the core; the map writer and edit intents may change shape. Piece 1 of `2026-12-21-editor-suite.md`. Decided: `content/maps/*.toml`
becomes the **source** of the world; the 12 area scenes are imported once and retired.

## Goal
Press a key in the running game, enter Editor Mode, move and place objects and NPCs on a live world, undo, and save
to `content/maps/`. No Godot editor needed to change the world.

## Steps (each one commit; tests named)
1. **Freeze the TOML as truth.** Run the exporter once more, commit. Check that nothing the game shows lives only in
   scenes (instanced templates, scatter, relief, hills, lights, loose nudge/yaw/scale). Gaps are listed and each gets a
   TOML field or is dropped on purpose. Test: server and client load every square unchanged; `studio check --godot`.
2. **Retire the scene export.** Stop CI's "scenes match maps" check, drop `areas/*.tscn` and the `map_export` nodes and
   palette dock (keep the catalogue and starters, which the editor reuses). Update `docs/design/maps.md`. Test: CI green.
3. **Map writer in `shared::map`.** Serialise a square back to TOML, stable order, so a no-op save is byte-identical.
   Test: round-trip every file in `content/maps/`.
4. **Edit intents (risky: ADR, tests first).** `EditPlace`, `EditMove`, `EditRotate`, `EditDelete` for objects, NPC
   spawns and item spawns, accepted only from a character with `editor` rights on a dev server. The server applies them
   to the live world (collision rebuilt for the tile, nearby clients told through the interest grid) and keeps an
   edit journal per square. Tests: collision follows a move; a non-editor is refused; two squares stay independent.
5. **Save and undo.** `::editor save` writes dirty squares through the map writer; undo/redo is a stack of inverse
   intents kept by the editor session. Test: place, move, undo, redo, save, reload equals expected.
6. **Editor Mode in the client.** Toggle key; free camera; tile cursor and grid; click and box select; gizmo drag with
   snap; palette browser (search, categories) from the existing catalogue; hover tooltip with content key and tile;
   status bar with dirty squares. Test: a GDScript smoke that enters the mode, places, moves, deletes.
7. **Pass test run** by the user (below).

## Risks
- The importer may expose scene-only content; step 1 is there to find that before anything is deleted.
- Edits change shared state in a running world; mitigated by dev-server-only, a journal and a save-time `content-check`.
- The 79k-line scenes disappear from the repo; git history keeps them.

## Out of scope (to `backlog.md`)
Terrain brushes, trigger volumes, NPC route drawing and the script panel (piece 2); data and UI editors (pieces 3, 4).

## Checking
`studio check` (full) at each risky step; the Godot smokes at steps 1, 2 and 6; one diff review on step 4.
Pass test: start the game, press the editor key, move a lamp and a stall, place an NPC, save, restart: it is all there.

## Log
- 2026-12-21 step 1: `cli.gd -- --check` gives `MAPS_OK` (maps equal scenes). No runtime code (client, server, shared, client-ext) reads `res://areas`; only the exporter, the Jig World tab, `make_*.gd` generators and the area palette do. So the TOML already holds everything the game shows. Step 2 must also retarget or retire `client/tools/make_world.gd`, `make_city.gd`, `make_arena.gd`, `tools/world/*.py` and Jig's World tab.
- 2026-12-21 step 2: removed 12 area scenes, the exporter and its tests, node scripts, palette dock, Jig World tab/gizmo, make_world/city/arena, grainlands.py, world_overview.tscn; `cli.gd` now only runs the model and square checks (`MAPS_OK`); `studio` lost its `export` mode; CI step renamed. Kept: catalogue, templates.gd and starters (untested now: their tests lived in export_test.gd). `studio check --godot` and `--changed` green.
