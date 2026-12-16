---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-16
---

# Places from blueprints, Brakeman's Cross first

Status: approved. Blueprint redrawn with the user's arrival (cart out of a tunnel in the west); building the grey version.

## Goal
Each place looks planned by someone: a layout with a reason, buildings that belong to it, props last. One place goes all
the way before the next starts, so what we learn is paid for once. Direction: `docs/world/blueprints/direction.md`.

## Steps
1. **The blueprint.** User scribbles on it, we redraw until they like it. Docs: `world/junction.md` layout. No game changes.
2. **Grey version.** New layout in the real game as plain blocks, on a branch: terrain, walls, routes, every NPC, shop,
   bank, resource and quest target moved to its new spot. Tests: `content-check`, scenario tests, world smoke updated.
   **The user walks it and approves before any art.** Risky: saved characters may stand inside a new wall; test that an
   old save loads onto a free tile. One review of the diff.
3. **Screenshot rig.** Fixed cameras for arrival, views A to C and the four rotations, so every later step is judged in
   the same shots. Docs: `tech/godot-tools.md`.
4. **Line kit and cargo.** Track, ballast, crossing, tarped cargo stacks in three ages. Cargo walls go up first.
5. **Buildings.** Wall and roof kit that joins into terraces, then the signal box, ticket office, Bel's, clinic.
6. **Edges and ground.** Yard wall, canal bank and step, desire paths, ruts.
7. **Props and light.** Work clusters placed by hand. CC0 packs where they fit, shown to the user before downloading.
   Today's scattered dressing in this town is removed here.
8. **The three hidden details**, then frame time against today at 1080p. **User plays it.**
9. **Write down what worked** in `design/assets.md`, replacing the scatter recipe. Then blueprint the market town.

## Risks
- Moving a starting town touches quests, routes and tests at once. That is why step 2 is grey and on a branch.
- Tiles are square and streets are not: angled walls need care so nothing blocks invisibly. Step 2 finds this early.
- Examine lines and any new names are placeholders for the user to replace.

## Out of scope
Market town, Cokeworks, Pleasant Acres (each gets this plan's steps afterwards), interiors, day/night, MCP servers.

## Checking
`studio check` and `godot world` on every step that changes the map; the fixed screenshots on every art step.

## Log
- 2026-12-16 Approved ("Let's give it a go"). Added by the user: the west end is a tunnel, and a first login arrives from it on a cart and gets off at the platform. Terrain and scenery tech may change to support the design.
- 2026-12-16 From the user, for placing the track: it is full size (4 tiles wide), and the town makes room by moving the whole track north. People on the platform must never clip with train cars (`workbench_sets/track_row.json` shows the clearance).
- 2026-12-16 From the user: the track stays raised and is crossed only at crossings or underpasses (the underpass is a model the Line kit still needs), and the platforms go up to match it.
- 2026-12-16 Platforms are loading docks, level with a wagon floor (the user picked this of three heights). 1.5 m in the game, whose ground heights step in quarter metres: `flatten` for the dock, `ramp` for the carts, and the drop at the edge is a cliff so nobody walks off.
