---
status: playtest
milestone: m3
depends: []
updated: 2026-12-16
---
# Rendering modes in the game

Status: built, waiting for the user to try it. Developer builds only, client only.

## Goal
Look at the running game as wireframe, clay, flat colour and so on, and hide whole kinds of thing (terrain, scenery,
characters) to see what a place is made of. No server, protocol or save changes.

## What you get
`Esc` > Settings > Developer, next to the overlays:
- **View as** (one at a time): Game, Wireframe, Unshaded (colours, no light), Lighting only (clay), Normals, Overdraw.
- **Show** (each on its own): Terrain, Water, Scenery and buildings, Characters, Items on the ground.
- A **Reset** button. Nothing is remembered between launches, so the game never starts up looking broken.
- `::view wireframe`, `::view game` in chat for the same without opening the menu, listed in `F2`.

## Steps
1. **View as.** A small `dev_render.gd` that sets the viewport's `debug_draw`, so streamed squares and batched
   MultiMeshes are covered without swapping any materials. Wireframe needs `set_debug_generate_wireframes` on before
   the first mesh is made; measure load time and memory with it on in debug builds, and if it costs, put it behind a
   `--wireframes` flag. Tests: UI smoke (the control sets the mode, Reset clears it). Docs: `design/interface.md`,
   `tech/godot-tools.md`.
2. **Show.** Tag what `map_view.gd`, `entity_view.gd` and the ground items draw with a kind, and toggle by camera cull
   mask, so what streams in later obeys and nothing is rebuilt. Tests: world smoke (hide scenery, `::tele` to another
   square, still hidden; Reset brings it back). Docs: `tech/system-map.md`.
3. **`::view`.** Client-side command like `::shot`, with completion and a line in the help window. Tests: UI smoke.
   Docs: `tech/commands.md`.

## Risks
- Godot's wireframe is plain lines, not the coloured-by-facing one on the workbench. Porting that means overriding
  materials on everything that streams in; not worth it unless the plain one disappoints.
- Some custom shaders (departure effect, ground) may look odd in a debug view. Acceptable for a developer tool.

## Out of scope
A player-facing photo mode or style filters; per-object inspection; texture and UV views.

## Checking
`studio check --changed`, `studio godot ui`, `studio godot world`, and a screenshot of each view at `::tele market`.

## Log
- 2026-12-16: built in three commits. Wireframe generation had no measurable load cost, so no launch flag.
