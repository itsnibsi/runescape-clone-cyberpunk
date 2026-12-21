---
status: in-progress
milestone: m4
depends: [2026-12-20-city-redesign.md]
updated: 2026-12-20
---
# The City, done properly

Status: proposed. The Axis is in the game as a first, fast build (`world/megacity.md`): right scale and look, but its code is
named for the place, its props were never checked against collision, and sound, music, quests and people are thin. This plan
redoes it as general systems with the City as data, in phases; each phase is judged by the user before the next starts.

## Goal
A City that is dense, alive and varied, whose every pole, prop and car is checked, with its own sound and music, landmarks and
quests, and none of the code knowing it is "the City": the market, the Line and later regions reuse every system.

## Phase A: ground work (approve this first)
1. **The launch freeze.** User's launch logged no "first frame drawn" (mine did, at 11 s, twice). Add timing per build stage
   (district items, kits, life, shaders) to the `[login]` log, reproduce on a cold shader cache and the user's own save, fix the
   cause. Done when 5 cold launches draw in under 15 s. Test: a launch-timing line in `studio godot shot`.
2. **Generic place systems (ADR).** Split `city_district.gd`, `city_life.gd`, `axis_life.gd` by function, not place:
   `area_dressing` (draws any area's district data), `traffic` (routes, signals), `sky_lanes`, `crowd_dressing`,
   `ambient_sound`. District data is a documented format (`design/maps.md`); the City, the market and the Line's fleet all use it.
   Generators likewise: `axis_game.py` becomes a `district_build` tool fed by `axis_plan`. No behaviour change; scenarios and a
   screenshot diff must match. Content data stays one file per region (data, not code).
3. **Placement and collision checker.** One tool, run by `studio check`, that fails on: a prop or pole on a blocked tile or on a
   footway's centre line, a door or shop front without a clear tile, a lamp in a lane, a vehicle route through a building, a prop
   floating or sunk, anything unlisted in the register. Tests first (it is the safety net for everything after).
4. **Performance budget.** Measure frame and server tick per sector (server `world_us` spiked to 50 to 60 ms in the user's run
   with one player: find the 140 people's cost), set budgets in `design/maps.md`, batch and cull to meet them.

## Phase B: paper and pipeline (one sector first, per `rules/review.md`)
5. **Sector briefs and reference sheets** for the eight sectors and the Procession: purpose, people, economy, landmarks, props,
   tone, palette, sound, as B&W plan plus a reference sheet (`world/art-direction-references.md` format). Sector 1 first.
6. **Model pipeline**: reference sheet, part list, kit module, in-game check, one custom landmark model per sector.
7. **Sector 1 built to its brief** (landmark, props, detail, people), judged in play; then the other sectors, one per commit.

## Phase C: life
8. **Landmarks and quests**: three City quests (arrival, a shop-chain errand, a Tribunal or Spire hook), examine texts, dialogue.
   Names, lines and tone are the user's call: options with a recommendation when we reach it.
9. **Sound design**: a design doc (buses, ambience per sector, footsteps by surface, signals, UI), volume sliders in Settings,
   the jingles reworked. Music: a short adaptive score per sector. I can only synthesise placeholders: options below.
10. **Systems that make it a place**: signals that stop walkers (server), the monorail rideable (server, risky), shop interiors
    for the arcades (scope open), crowds that react to rain and night.
11. **Character customization**: body, face, hair, clothes, colours at creation, and a tailor in the City. Saves change: risky,
    tests first, migration, one review.
12. **Graphics**: wet street response, decals and grime, light shafts and signage glow, within the budget of step 4.

## Needs the user's call (options, recommendation first)
- Music: synthesised score by me, tuned by your notes (recommended); or you source or commission it and I build the engine.
- Customization scope: creation screen plus a City tailor (recommended); or creation only; or full wardrobe and dyes.
- Interiors: none yet; just the Exchange and one arcade shop (recommended); or all 22 shops.

## Risks
Large: phases A to C are weeks of work, so each phase ends in a playtest and nothing past it starts unasked. Step 2 touches
every district, so it ends with a screenshot diff of the City and the market. Steps 10 and 11 touch the server, saves and the
protocol: risky, tests first, `studio check`, one review.

## Out of scope (to `backlog.md`)
Other regions' own rebuilds, factions' full storylines, a second city, trading with the Exchange.

## Checking
Phase A: launch timing, scenarios, screenshot diff, `studio check`. Later phases: the user's playtest.

## Log
- 2026-12-20: written after the user asked for the City to be redone from the ground up; waiting for approval of Phase A.
- 2026-12-21: Phase A done, waiting for the user's play. Freeze: loading every model at once after a teleport hung the game under load (two clients, every time); loads now wait and run four at a time, and debug builds log `[perf]` and `[hitch]`. The three place-named scripts are `client/scripts/district/` (ADR 0030). `placement.rs` found 66 walk-through signal posts (now solid). Budgets measured and in `design/maps.md`; release server 0.4 to 0.7 ms a tick.
- 2026-12-21: Phase B step 5 for sector 1: brief, reference table and black-and-white plan in `world/city/sectors/` (`tools/world/sectors.py` checks it, 0 faults). Landmark C (Lantern Stair) chosen.
- 2026-12-21: step 6/7 started for sector 1: `lantern_stair` model in `axis_kit.py`, placed from `sectors.py` by `axis_game.py`; the old shanty fill is cleared from planned courts and existing-model props are placed from the brief (stall, generator, bench, bin, terminal); 5 unused shack ids retired. `sectors.py` gained an accessibility flood fill, sight lines and a GeoJSON export. `placement.rs` and `roads.rs` pass. - 2026-12-21: all sector 1 props modelled (`axis_kit.py` `court_props`), placed from `sectors.py` with whole-footprint blockers, wall-hung pieces marked `hang` (blocks nothing; `placement.rs` skips them), and sector 1 as a workbench set (`s1_block.glb` + `sector1.json`). Waiting for the user's play-test of sector 1 before sector 2.
