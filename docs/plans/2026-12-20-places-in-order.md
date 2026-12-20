---
status: in-progress
milestone: m4
depends: [2026-12-16-places-from-blueprints.md, 2026-12-20-art-direction.md]
updated: 2026-12-20
---
# The other areas, in order: Brakeman's Cross, Cokeworks, Pleasant Acres

Status: in progress. Step 0 playtest done (2026-12-20); its fixes are in (below). The market pilot
still waits on the user's re-judgement before anything spreads to Cokeworks or Pleasant Acres
(`2026-12-20-art-direction.md`).

## Goal
Finish the three existing Line towns in order, reusing the salvage kit and blueprint recipe, so each
reads as planned by someone and in the neon-salvage-frontier style (`world/art-direction.md`).

## Steps
0. **The gate (no commit).** User judges the market pilot (`::tele market`, same-camera before/after
   in `world/pilot-street-before-after.png`) and Brakeman's Cross (`::arrive`, walk it, `::plan`).
   Fixes from their notes feed step 1; a no on either stops this plan here.
1. **Brakeman's Cross, finished.** Playtest fixes, the Line underpass model, the south-east billboard
   hiding the east cargo, and the three catalogue footprints `map_export -- --check` already fails on
   (`cross/signal_box`, `cross/tyre_stack`, `town/works_barrow`). Tests: `studio godot world`, `::plan`
   flags clear, fixed-camera shots. Docs: this plan's Log, `junction.md` if the town changed.
2. **Brakeman's Cross, hidden details and frame time** (places plan step 8). Tests: `studio godot
   shot` fixed cameras; frame time at 1080p against today. Docs: `design/assets.md` — what worked,
   replacing the scatter recipe.
3. **Cokeworks blueprint.** `direction.md`'s bands (line, coal, ovens, work road, cottages, slag
   ridge; chimney landmark, ember accent) drawn top-down with numbered views; user scribbles until
   they like it. No game changes. Options back to the user: oven-bank length vs cottage closeness
   (recommended: closeness — "thirty steps from something that can kill you").
4. **Cokeworks grey version, on a branch. Risky** (saves may stand inside new walls; one diff review,
   old-save-loads-onto-free-tile test). Every NPC/shop/resource moved by key, not coordinates.
   Tests: `content-check`, scenario tests, world smoke, `world-doctor`. Docs: new `world/` page.
5. **Cokeworks: compare and walk.** Fresh-eyes plan-vs-blueprint compare (`blueprints/how-to.md`
   prompts), checklist, user walks the grey town and approves before art. Tests: `::plan` flags.
6. **Cokeworks art.** Oven bank and chimney first, cottages, salvage kit reused (not remade), props
   and light last; three hidden details. Tests: fixed shots, `studio godot world`. User plays it.
7. **Pleasant Acres blueprint.** `direction.md`: gate, boulevard, oval of 16 houses round the lawn,
   model home repeated exactly with 4 broken. Options to the user: which 4 break (recommended:
   one converted to a workshop, one shuttered, one overgrown, one annexed with containers).
8. **Pleasant Acres grey, compare, walk** — steps 4–5 as for Cokeworks, by key, same risky review.
9. **Pleasant Acres art.** The one obsessive house first, repeated; mint and cream; salvage kit
   reused at suburb weight (containers, roof tech, cables). Tests: fixed shots, world smoke.
   User plays it. Then update `STATUS.md`, `backlog.md`, and close the places plan.

## Risks
- Moving towns touches NPCs, quests, routes and tests at once; key-based tests and the grey branch
  are the containment (places plan, step 2).
- Square tiles vs angled streets can leave invisible blocking; the grey walk finds it early.
- Cokeworks' square already spikes at 414 ms on arrival (backlog); do not worsen it, measure again.

## Out of scope
Genuinely new areas, interiors, day/night, character gear and augmentation visuals, the UI skin and
audio — each its own later plan. Examine lines and names stay placeholders for the user.

## Checking
Per step: `studio check --changed`; every map step also `studio godot world` and the fixed shots.
Full `studio check` before any push, and one review of each grey-version diff.

## Log
- 2026-12-20 Proposed, after the user picked "areas in order" over gear, UI skin, audio and new areas.
- 2026-12-20 Step 0 playtest verdict: board clips the station roof; a stall and lamps sit mid-street (market);
  second intro fade goes to the farm; the cart is a toy cart and the player clips the platform arriving; the
  market looks little changed. Fixes made the same day: board moved to the crossing (clear of the canopy, and
  the tram now stops there, so arrivals step down the crossing ramp not the dock face); cart replaced by a
  full-size car with doors held open (`cart_model.gd` deleted); intro shot 2 re-anchored to Array Halt and the
  solar field; market stalls spread to the square's edges with their traders, lamps re-placed at street and
  square edges, centre cleared. Maps re-exported; `content-check`, GDScript check and the arrival-leg test
  pass; plan and ground shots checked. Remaining in step 1: hidden details, frame time, the user's re-judgement.
- 2026-12-20 Follow-up: the NW-corner stall still stood in the street mouth; moved from (146,29) to the south
  canal edge (147,14) with its trader, and the last two flagged lamps nudged to house frontages. `::plan` now
  flags only the west-street sign (backlog).
- 2026-12-20 Step 1, footprints: `map_export -- --check` is clean (`MAPS_OK`). The model check now measures only
  geometry below 4 m (roofs and power lines may oversail); the signal box's stair post, mast and frame moved inward,
  the tyre stack and works barrow trimmed (`cross_kit.py`, `town_kit.py`, models rebuilt). Also: the market terminal
  now faces the street, not the holo sign. Left in step 1: Line underpass model, south-east billboard, hiding details.
- 2026-12-20 The user judged the market pilot and the step-0 fixes "looks good". The south-east billboard no longer
  hides the east cargo (shot from (50,44): billboard legs stand north of the track, cargo clear); backlog item closed.
  Left in step 1: the Line underpass model (needs a placement and look agreed first, review rule), then step 2.
- 2026-12-20 User's second walk: board stood in the road, the tram stopped at the road not the platform, the
  platform-slope lamp and the north barrier faced the wrong way, the signal box was nearly on the road. Fixed: board
  onto the platform deck at (34,39) (clear of the canopy; the tram now stops alongside it, `STOP_REACH` 5 to 7),
  slope lamp turned to light the ramp, north barrier turned to reach over the road, signal box 3 tiles west (pine and
  the watcher's loop moved with it). Underpass to go between the solar field and Brakeman's Cross.
- 2026-12-20 Layout lint added (`content-check --layout`, `commands.md`). First run over the whole world: no duplicate or
  overlapping solid objects, no track over grade, no walled-off ground with anything usable in it, no usable object with room
  for fewer than three. Fixed: a tyre stack stood in the junction river (5,5 to 7,5); the market quay (x 85 to 118, y 11 to 16) had
  no light, two lamps added at (97,15) and (110,15), same facing as the lamp at (131,15). Findings left (backlog): Cokeworks has
  1 lamp and Pleasant Acres 4 across their whole squares (for the blueprint steps), the derailed wagon at (560,45) has one tile
  in the river, and the underpass side slopes are 1 m a tile (steep walks) by design.
