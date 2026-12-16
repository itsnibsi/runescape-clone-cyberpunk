---
status: proposed
milestone: m4
depends: []
updated: 2026-12-16
---

# Loose scenery, and one corner that looks like corner3

Status: proposed, waiting for your approval. No code written.

## Goal
Tiles keep deciding how the game plays; the art stops being stuck to them. Then prove the look on one market corner
against `target/shots/corner3.png` (loose placement, density, uneven ground, pooled light) before touching other areas.

## Part 1: the tool
1. **The format.** A placement gets optional `nudge` (x, y within its tile), `yaw` (degrees on top of `rot`) and `scale`
   (0.8 to 1.25). Server and collision ignore all three. Tests first: old maps parse unchanged, ranges are refused,
   collision is identical with and without them. Docs: `design/maps.md`.
2. **Drawing it.** The client applies them to single and batched pieces; hover and click boxes follow the model. Tests:
   export round trip, world smoke clicks a nudged object.
3. **Dragging it.** As in your video: drag a piece freely in the editor with its owning tile drawn in green, cross into
   the next tile and that one takes over. Keys to turn and resize, one undo step each. Walls and doors keep snapping.
4. **Guard rails.** `content-check` refuses a blocking piece nudged or turned so far that it visibly leaves its blocked
   tiles (invisible walls). Buildings get a few degrees at most. Clutter is unlimited. Tests: each case.

## Part 2: the corner (the north-west of the market square)
5. **Uneven ground.** Broken paving, patches, puddles and drains as flat batched pieces you walk over.
6. **Clutter kit.** About 15 pieces in `town_kit.py`: crates, sacks, pallets, cable runs, gutters, weeds, signs.
7. **Dress it.** Place the corner by hand with all of it: stalls crowding in at angles, things against every wall.
8. **Light it.** Warm pools with dark between, strung bulbs that cross the street, lit windows spilling on the paving.
   Measure frame time against today in the same view; it must hold 60 fps.
9. **You walk around in it.** Before and after shots, then you play it. **Stop here until you say it's the dream.**

## Part 3: only after step 9
10. **Write the recipe** into `design/assets.md`: densities, light spacing, how loose is loose, from what you approved.
11. **The rest of the market**, street by street, one commit each.
12. **Brakeman's Cross**, then **Cokeworks**, then **Pleasant Acres**, each with its own clutter and light. Acres should
    stay unnervingly straight: a suburb where everything is aligned is the joke. You look at each before the next.

## Your calls (my recommendation first)
- **The light in the corner.** (a) Always dusk in the market, like corner3. (b) Keep today's light and add the lamps.
  I recommend (a): a lot of what you liked in that shot is the hour. Cheap to change at step 8.
- **Rain.** (a) Sometimes, with puddles that stay. (b) Always, like the shot. (c) Never.

## Risks
- Frame time: 1080p is already near the 60 fps limit, and density and lights both cost. Clutter is batched, most lamps
  are faked glow without a real light, and step 8 measures it.
- Crowding can hide things you need to click. Anything usable keeps a clear silhouette; step 9 is partly for this.
- No saves, items, economy or protocol changes.

## Out of scope
Removing tiles, diagonal collision, interiors, new quests or NPCs, terrain height.

## Checking
Per step as named, `studio check`, `studio godot world`, and same-camera screenshots for every look step.
