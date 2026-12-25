---
status: approved
milestone: m4
depends: []
updated: 2026-12-25
---
# The editor suite: in-game world editor, UI editor, data editor

Status: approved 2026-12-21. Decided: editor is **in-game**; **world editor first**, then data, then UI. WIP limit lifted for this plan. The user's direction (2026-12-21): worldbuilding by prose and generator
scripts has not worked; build **manual, production-grade authoring tools** and make the world with them.

## What exists today (so we extend, not restart)
- World: areas are Godot scenes (`client/areas/`), built with the palette and exported by `addons/map_export` to
  `content/maps/*.toml`. Editing happens in the Godot editor, not in the running game; `tools/world/*.py` generate
  layouts from scripts. `world_gizmo.gd` and the Jig World tab only inspect.
- UI: window layout is plain data (`ui/layout.gd`); windows are hand-written GDScript, not described by data.
- Content: TOML in `content/data/` with a loader, schemas and `content-check`. Jig has an Explorer and Quest Lab that
  are read-only. Nothing edits.
- Server already has dev commands (`::spawn`, `::item`, `::arrive`), a workbench with live reload, and repro bundles.

## Goal
Author the world, UI and content by hand with real tools, in the running game where possible.

## Steps (pieces, in build order; each becomes its own plan)
1. **Editor mode in the running game (the spine).** One key toggles Editor Mode in the client against a local server
   that has `editor` rights. Free camera, tile grid, selection, undo/redo, save to the same `content/maps` format.
   Edits are *intents* to the server (`EditPlace`, `EditMove`, `EditDelete`, `EditTerrain`), so the server stays
   authoritative and the world stays live (NPCs keep walking while you edit). Saved maps stay the one source of truth.
2. **World tools on that spine.** Props and objects (palette browser, move/rotate/snap, multi-select, copy/paste,
   prefab groups); NPC spawns and routes; terrain height brush and surface paint; trigger volumes (area, enter/leave,
   linked to a Luau handler) drawn in the world; collision and zone overlays; a script panel to edit and hot-reload the
   attached Luau.
3. **Data editor.** Forms generated from `content/schemas`: items, NPCs, objects, recipes, shops, quests, abilities,
   with validation from `content-check` shown live, reference pickers by content key, "used by" lists, id-lock
   handled for you, and a Luau editor with typings. Writes TOML back preserving comments and order.
4. **UI editor.** A declarative UI format (`ui/*.toml`: containers, anchors/margins, stacks, grids, tabs, windows,
   overlays, labels, buttons, lists, meters) rendered by one runtime widget builder, plus an editor with a widget
   palette, tree, property inspector, live preview at several resolutions and theme tokens. Existing windows move
   onto it one at a time; ones that need code keep a script hook.
5. **Polish pass.** Shared editor chrome (docks, shortcuts, command palette, search), autosave and crash recovery.

## Decided
Maps are saved as TOML, which becomes the source; scenes are retired.

## Risks
- A UI-description layer can grow into a second engine. Cap: it describes layout and widgets only; behaviour stays in
  GDScript.
- Edit intents widen the protocol and touch saves/maps (risky class: tests first, ADR, review).
- Scope is large; each numbered piece is its own plan with its own pass test before the next begins.

## Out of scope (to `backlog.md`)
Multiplayer/collaborative editing, a public mod kit, Blender-style mesh modelling, animation and cutscene editors.

## Checking
Risky class: tests first for the edit intents and the TOML round-trip, `studio check`, one diff review, then a
launch for the user. Pass test (piece 1):
Start the game, press the editor key, move a lamp and a stall, paint terrain, save, restart: the change is there and
`studio check` is green.

## Log
- 2026-12-22 pieces 1 to 3 (map editor, world tools, data editor with scripts) are built; piece 4, the interface, is `2026-12-22-ui-from-data.md`, not started.
- 2026-12-25 piece 4 built via the UI plans (the UI editor plan is closed, in git). The UI-from-data remainder is closed the same day: the make window moved to `content/ui/make.toml`, and dialogue, departures, options, help, login, the `Esc` screen, ribbon and tracker stay hand-written by decision (custom drawing or client-local controls; `ui-format.md`, "What stays hand-written"). Piece 5 (shared editor polish) remains.
