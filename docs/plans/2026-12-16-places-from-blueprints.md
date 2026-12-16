---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-16
---

# Places from blueprints, Brakeman's Cross first

Status: approved. Grey town built and being replaced by models one at a time (step 4); blueprint redrawn from the town as built.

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
4. **Line kit and cargo.** Track, crossing, tarped cargo stacks in three ages (ballast ends: backlog). Cargo walls go up first.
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
- 2026-12-16 Grey town built on `feat/brakemans-grey`; tests find NPCs and objects by key. Next: the cart arrival, then a color-coded top-down outline of the built town to compare against the blueprint (user's idea: compare the two side by side by analysis, not an overlay). Known: the town is squashed north to south compared with the drawing.
- 2026-12-16 Cart arrival built: first login rides from the tunnel to the platform, `::arrive` replays it. The cart is plain shapes until the art pass, and "Coming in to ..." is placeholder text.
- 2026-12-16 After the user's first ride: shorter (about 14 s), higher angle. Planned camera moves are keyframes played by `camera_rig.play()` (`client/scripts/camera_move.gd`), reusable for later scenes.
- 2026-12-16 `::plan` built: the town from above, color-coded, for comparing with the blueprint. First comparison: town squashed north to south (35 m Line to canal, 62 drawn), no reveal round Bel's, platform cargo missing, no lane to the cookfire, market starts right against the town, a few buildings overlap.
- 2026-12-16 Re-laid from the comparison: canal bent south round the town, one way round Bel's into the square, two cargo piles on the platform, lane to a loading step. `::plan` shows which way screens and signs face. The method is written down in `world/blueprints/how-to.md`. Next: the user walks the grey town.
- 2026-12-16 After the user's walk: stop moved west and platform deepened, timetable and a sign to Bel's on the wall you face getting off, two-sided billboard, lamps turned and moved to the street edges. `::plan` flags bad lamps and fronts.
- 2026-12-16 Second ride: the cart stopped short of the platform slab, so the slab now runs 20 tiles with the stop inside it. Off the cart, the camera goes out over the town, round it and down behind the player (10 s, any camera input ends it).
- 2026-12-16 From the user, for placing the track: it is full size (4 tiles wide), and the town makes room by moving the whole track north. People on the platform must never clip with train cars (`workbench_sets/track_row.json` shows the clearance).
- 2026-12-16 From the user: the track stays raised and is crossed only at crossings or underpasses (the underpass is a model the Line kit still needs), and the platforms go up to match it.
- 2026-12-16 Platforms are loading docks, level with a wagon floor (the user picked this of three heights). 1.5 m in the game, whose ground heights step in quarter metres: `flatten` for the dock, `ramp` for the carts, and the drop at the edge is a cliff so nobody walks off.
- 2026-12-16 Placed in the grey town and coloured, on the user's ask: the Line moved one row north, full-size track from the tunnel to x 57 (old rails east of that for now), a refitted level crossing at x 20..23 with the ground raised 0.5 m under it, and the loading dock at 1.5 m with a ramp from the south. Next: the user walks it (`::arrive`).
- 2026-12-16 First cargo stack placed on the east end of the platform in place of one grey pile, approved in game. Next: the other two cargo ages, grey first on the workbench.
- 2026-12-16 Oldest cargo stack (tin roof and tyres, picked of three) placed beside the first. Both take their grey piles' spots and angles, approved. Next: the third cargo age.
- 2026-12-16 Blueprint redrawn from the town as built (third draft, on the user's ask): ground from the map files, shapes measured off `::plan`. It is the design the art steps follow now. The drawing showed cargo reaching into the full-size track and Mara away from the scales; fixed, and the west cargo thinned to four stacks, none north of the Line (the user: not so many boxes by the track).
- 2026-12-16 All the remaining town models drafted in one pass, on the user's ask (buildings, tunnel, yard walls, footbridge, props, the newest cargo): `tools/blender/cross_kit.py`, seen together at their map positions in the workbench set `brakemans_cross`. Next: the user's notes on the bench, then placing.
- 2026-12-16 Placed, with the user's notes: houses h and i removed, Bel's three tiles east, the billboard across the Line facing the platform, a statue in the square, the scales against the yard fence with Mara. Signal box redrawn, street tech and the dock canopy refreshed, trees and bushes regrown (`low_poly_tree.gd`, all places). Next: the user's playtest.
