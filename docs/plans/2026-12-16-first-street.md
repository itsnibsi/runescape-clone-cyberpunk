---
status: playtest
milestone: market-town
depends: []
updated: 2026-12-16
---
# The first street of the market town

Status: all seven steps built on 2026-12-16. Waits for the user to walk it (`::tele market`).

## Goal
You leave Brakeman's Cross east along the rails, turn into a real street, and walk it to a small market square with
people in it. In the normal game, at real scale, in the look of `dev/street_corner.tscn`. About 70 x 50 tiles: eight
buildings, four stalls, a dozen people. Enough to judge the town by before building the rest of it.

## Where (the user's call)
- **A. The scrap field between the rails and the canal, x about 110 to 180 (recommended).** A minute's walk from the
  start, nearly empty today, on the way to Cokeworks, and the existing footbridge becomes a way into town.
- B. North of the rails at the same distance, under the power lines. More room to grow, no water.
- C. Further out, about x 210, nearer Cokeworks. A real journey, but a long walk for every new character.

## Steps (one commit each)
1. **Kit pieces as map objects.** Four houses, three stalls and the lamp as `object.*` with footprints that match their
   walls. Grid stays quarter-turn; the crooked angles are baked into the models inside their footprints.
   Tests: `content-check`, map CLI `--check` bounds. Docs: `design/maps.md`.
2. **Buildings get out of the camera's way.** A house between the camera and you fades like the trees do.
   Tests: world smoke assertion, screenshots from four sides. Docs: `design/maps.md` > Look.
3. **Lay the street.** Clear the site, pave, place buildings, stalls, lamps and clutter in the area scene, export, add
   `::tele market`. Tests: `world-doctor` (everything reachable), a scenario walking junction to square.
   **Risky:** a save standing where a wall now is must load onto a free tile; test first. One review of the diff.
4. **Put people in it.** Stallholders who stand, townsfolk on routes, an animal or two. Placeholder names by job
   ("Trader"); no dialogue or lore yet. Tests: `content-check` routes. Docs: `world/market-town.md`.
5. **Weather and light for the town.** Rain, wet paving, lit windows and strung bulbs while you are in it, fading out
   as you leave. Client only. Tests: world smoke enter and leave.
6. **The landmark on the horizon.** The broken arc, visible from the street and from Brakeman's Cross, placeholder
   shape. Tests: screenshots from both.
7. **Measure.** `studio godot route` with a market stop. Target: 60 fps standing in the square. Fix what is over.

## Risks
- Snapping to the tile grid may lose some of the crooked charm of the look test. Step 3 ends with a side-by-side; if it
  reads as sudoku again, a free-angle field on map objects comes before step 4.
- The kit is four houses. Eight buildings will repeat unless step 1 adds paint and roof variants.

## Out of scope (to `backlog.md`)
Going inside buildings, shops that sell, the four new skills, quests, redoing Cokeworks or Brakeman's Cross, the arrival.

## Checking
`studio check` and `studio godot world` per step; done only when the user has walked it and likes it.

## Log
- 2026-12-16: steps 1 to 3 built (kit objects with the see-through in their shader; street and square laid).
- 2026-12-16: step 4 built (thirteen townsfolk: four stallholders, a weighmaster, shoppers, porters on routes).
- 2026-12-16: step 5 built (rain in spells over the town, fading out 22 m beyond it).
- 2026-12-16: step 6 built (the arc is a horizon landmark north of town, like the Mountain).
- 2026-12-16: step 7: market idle 8.5 ms avg (p99 11.2), walk 8.5 ms; arrival over budget like the other stops; Junction idle 12.6 ms with the town now in view.
