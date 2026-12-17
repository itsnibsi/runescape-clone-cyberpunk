---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-17
---
# The second area: the Grainlands, first slice

Status: the west is built in its own models, playable end to end and uncommitted, waiting for the user's playtest. Farming and
the quest are not started. Goal and steps 1-3 below describe the dropped mountain version. Region design: `../world/regions/grainlands.md`.

## Goal
You walk west from the junction, over the mountain you arrived through, the land turns from rust to wheat, and twenty minutes later you have met Grainhold,
planted something, come back for the harvest and cooked it. A thin slice of the region, not its 63 squares.

In: the walk west over the mountain (about 6 minutes on foot: up through firs, the view from the top, switchbacks down
to the far mouth of the arrival tunnel, where Grainhold is; 2 or 3 things to find),
Grainhold as a small town, Farming 1-25, one quest. Everything else is closed off honestly (fences, a washed-out road).

## Steps
Each content step stops for the user's look first (`../design/content.md` > Review before building).
1. **Grainhold blueprint.** Top-down plan of the town: streets, bank, co-op shop, allotments, the dead station. User approves.
2. **Grey walk.** Grainhold in grey boxes at real scale, `::tele grainhold`. User walks it. Check: `map_export -- --check`.
3. **The way west.** The mountain and the road over it, grey, joined to the junction, edges closed. Today the world ends
   40 m behind the tunnel and the mountains are painted on the horizon, so all of this is new terrain. Check: scenario test that
   a new character can path from the junction to Grainhold; per-square budgets.
4. **Region data.** `regions.toml`, the region's name on entry, its own sky and fog. Tests: content validation. Docs: `maps.md`.
5. **The Farming ladder.** Crops, levels, grow times and XP as a table in chat, including how it feeds Cooking. User approves.
6. **Farming, server.** Risky (saves, items, protocol): tests first, `studio check`, one review of the diff. Skill appended
   to the list, per-character plots that grow in ticks, plant and harvest as audited item moves. Tests: old save loads at
   Farming 1, growth across logout and restart, item conservation, seeded yields. Docs: `skills.md`, `persistence.md`, an ADR.
7. **Farming, client.** Plot states you can read from across the field, menus, examines, skills panel. One crop first.
8. **Grainhold built.** One building kit piece on the workbench, approved, then the rest; bank and co-op shop working.
9. **People and text.** 8 to 12 townsfolk, names, lines and examines shown in chat first.
10. **"Short harvest".** Ten beats in chat, then dialogue and scripting, ending where the Spur quest can later begin.
    Tests: a scenario run of both endings. Launch for playtest.

## Yours to decide, when we reach it
- Names (step 4): keep "the Grainlands" and "Grainhold" (recommended: plain, and what locals would say), or "the Acreage"
  and "Commons", or "the Long Fields" and "Tally".
- How Farming feels (step 5): crops take 10 to 40 minutes and never die (recommended), or RuneScape-like with disease.
- Whether a new character may *start* in Grainhold: recommended no for this slice; it needs a second tutorial.

## Risks
- Six minutes of walking is long if the middle is empty; step 3 is judged on foot before anything is built on it.
- Farming is the first skill that advances while you are elsewhere or logged out; its clock and saves are the hard part.

## Out of scope (to `backlog.md`)
Running the Spur train, "The vote", Greenhouse Seven's 30+ beds, the grain elevator, the scarecrow parliament, Hunting,
Woodcutting, wool and linen, Flats raiders.

## Checking
`studio check --changed` per commit, full `studio check` for step 6. Every visible step ends with the game launched.

## Log
- 2026-12-16 Approved ("Begin"). First draft of the blueprint: `../world/blueprints/grainhold.png`. No game changes until the user approves it.
- 2026-12-16 User: the layout and mountains need much more work, and the track must continue west past the farm (the
  current blueprint ends it at a buffer stop). The map will end in the west at a mountain range, where the player comes
  from. A whole-world plan and new workflows are being brainstormed; no more building on the pass until that is answered.
- 2026-12-16 User: no mountains needed between the farm and the junction. Intro idea: fade in at the western range, ride past
  the farm, fade out, fade in on arrival at the junction. Sketches: `../world/blueprints/world-*.png` and
  `world-west-preview.svg`. Between farm and junction the user picked a dead solar field (not river bottoms, not the pass).
  Rest of the map not locked; Goal and Steps still say mountain.
- 2026-12-16 First draft dropped by the user: it ignored the arrival tunnel. Second draft, from in-game views: Grainhold is at the other end of the tunnel and the walk goes over the mountain.
- 2026-12-16 User locked the master map and west layout ("build the solar field and west farm area now"). Grey west built by
  `tools/world/grainlands.py`; the arrival tunnel and its mound are gone and the Line runs west. 3.5 min walk to the square by path search.
- 2026-12-16 User asked for all solar field and farm models and textures in one unattended night. Built: models in
  `tools/blender/west_kit.py`, layout in `tools/world/grainlands.py` (regenerates `the_west.tscn`, patches `outskirts.tscn`).
  Also: the portal and range, Greenhouse Seven, the sheep, 11 townsfolk, three Line stops, fishing, dogs, rats, wheat in the wind.
  The ride in for a new character is capped at its old 60 tiles. All names, lines and examines are placeholders.
- 2026-12-17 User: the farms looked stamped. Each farmstead now has its own layout, turn and trees (4 tree variants added), and the fields
  are cut unevenly with tracks, hedgerows and fence lines, in `tools/world/grainlands.py`. The solar field is unchanged (user likes it).
