---
status: proposed
milestone: m4
depends: [2026-12-20-art-direction.md, 2026-12-16-first-street.md]
updated: 2026-12-21
---
# Phase B: one street corner at final standard

Phase B of `strategy.md` section 4 (and Phase 1 of `vision.md` Part 2). Status: proposed, waiting for the user's yes.
Read `strategy.md` first; this plan only adds what that file does not say.

## Goal and pass test
One corner of the market town, **in the real game**, at the standard every other place will be held to: a two-storey
kit-built house, a stall row, a lit utility compound, a dozen people doing things, evening light and rain, walkable on
real collision at the real camera. The test is the user's: **they stand in it and say "that is our game".** No new
gameplay. If they do not say it, the art approach changes (step 8), and we have lost one corner, not a town.

## Where we start (checked 2026-12-21, on `art-direction-reassessment`)
Phase B is not from scratch. Most of the corner exists, but only as a **dev scene**, not in the game:
- `client/dev/street_corner.gd` (the pilot): cold base light, dark windows, caged work lights, substation compound,
  cable bundles anchored at both ends, roof tech, mast, signs, rain, puddles, walkers on paths (`_people()`, 8 models).
  Laid out from `world/blueprints/market-square.svg`; `--check` runs 22 clearance rules (all pass), `--plan` draws
  the top view. Before and after: `world/market-pilot-before-after.png`.
- The 26-model salvage kit (`client/models/salvage/`, 9,096 triangles in all) and the town kit
  (`tools/blender/town_kit.py`, houses and stalls).
- The user judged the market "looks good" (places plan, 2026-12-20), but the **live market is not re-laid**
  (`outskirts.tscn`): its stalls, traders, collision and anchors still follow the old layout.
- Interest radius is already 40 tiles (`shared/src/constants.rs`), so the vision's "wider radius" is done.
- Foundation reset is in `main` (PR 4): green checks, `studio check --godot`, `studio play --fast`, the ladders.

So Phase B is five gaps: (1) the corner lives in the wrong place, (2) people are a dozen walkers, not a place with
routines, (3) the house is a shell, not a final-standard building, (4) weather and light are dev-scene code, not
game systems, (5) nobody has measured it at the game camera and frame budget.

## Decisions for the user (each has a default; work does not wait)
| Question | Options | Recommendation |
|---|---|---|
| Which corner | A: the market square's south-west, where the blueprint's market row, compound and two houses meet. B: the quay edge | **A.** It is the one already planned, checked and judged "looks good". |
| Interiors | none; roof and upper floor fade when you stand under them; enterable ground floor | **Fade only.** Enterable houses are a separate plan (vision: "not in this milestone"). |
| Weather in the test | fixed evening and rain; a day cycle | **Fixed evening and rain** for the pass test, a `::weather` toggle for comparison. A cycle waits for Phase C. |
| Who are the dozen | client-only dressing; real server NPCs; mixed | **Mixed.** Traders and one quest giver are server NPCs (already, by key); the rest is client crowd dressing, which cannot touch state (CLAUDE.md scripts rule). |
| Names, lines, faces | placeholders now; user writes | **Placeholders**, logged in `decision-log.md` (strategy D7). |

## Steps
Each step is one commit, ends with the checks named, and updates the doc named. Order is by what is most likely to be
wrong first.

**0. Bring the branches together** (no feature). `art-direction-reassessment` is 48 commits ahead of the old main and
`main` now holds the foundation reset. Merge main into the branch, resolve `STATUS.md`, `playtest.md` and
`decision-log.md` by hand (keep both sides' entries), then run `studio check --godot` and `studio check` so the
branch is green on the merged tree. Strategy D4: main stays green, and the client counts. *Docs:* `STATUS.md`.

**1. The acceptance sheet.** Write what "that is our game" is checked against, before building, so it cannot drift:
four fixed cameras (gameplay camera at default zoom walking the street; the same camera at evening in the rain
standing at the stall; a close crop on the house; a pulled-back view with the landmark on the skyline), the five
screenshot tests from `art-direction.md` > Screenshot tests, and the numbers (frame time, light count, triangles).
`studio godot shot` takes all four at one command. *Docs:* a new section in `world/market-town.md`.

**2. The corner in the game, grey first. Risky: map data, NPC positions, saves may stand inside new walls.**
Re-lay the live market on the blueprint: stalls, compound fence, lamps, house footprints, with traders tied to their
stalls **by key, not coordinates**. Grey boxes only, no art, so the user can walk it before anything is dressed
(kill criterion: if the square feels crowded or the camera loses the player, fix the plan here, not later).
*Tests first:* `content-check --layout` (no overlaps, no blocked usable object), `world-doctor`, an old-save-loads-
onto-a-free-tile scenario, `studio godot world`. One review of the diff. *Docs:* `design/maps.md`, the blueprint if
it moved. **User walks it before step 3.**

**3. The house at final standard.** One two-storey house from the kit, then repeated with variation (the pilot's
house count): facade depth, shopfront, repaired layers (brick, patched plaster, tin, container extension), roof tech,
a lit and a dark window pattern from the layers rule (60/35/5), chimney smoke from the real cap. Collision matches
the footprint (`model_check.gd`: no new allowances). Upper floor and roof fade when the player is within their
footprint, tested at the game camera. *Tests:* `map_export -- --check`, fixed shots. *Docs:* `design/assets.md`.

**4. The stall row and the utility compound, dressed.** The three stalls (one lit by the compound), generator and
battery pair, terminal and vending machine on the frontage, the fenced substation with seams-only cyan, cable
spans anchored at both ends, ground ducts, clutter only in service corners. *Tests:* the 22-rule `--check` ported to
run on the live scene (the same rules, not new ones), layout lint, fixed shots. *Docs:* `world/market-town.md`.

**5. Light and rain as game systems.** Move the pilot's evening grade, lamp pools, puddle and oil meshes, and rain
out of `street_corner.gd` into data-driven client systems that any area can use (this is the `area_dressing` shape
from the City plan, not a new one). Cap dynamic lights per view and fall back (baked pool decal, then none) by
graphics tier (Settings > Graphics). Measure at 1080p: **60 fps on mid-range hardware is the pass line**, the
numbers go in `performance.md`. *Tests:* frame time before and after in `studio godot shot`; shot diff off-tier.
*Docs:* `tech/performance.md`, `design/maps.md`.

**6. The dozen people.** Twelve figures in the corner at once, in four groups: 3 traders and a technician (real
NPCs, standing work animations), 4 walkers on the street and aisle paths (client crowd, looped, avoiding the
player's tile), 3 loiterers (a pair talking, one waiting at the vending machine), 1 child or dog running. Roles
from `design/characters.md`: salvage technician pack, vendor with goggle band, medic apron, corporate clerk in the
pale uniform, fixer with relay pack; worn gear on the existing skeleton, no new rigs. Murmur and footsteps from the
ambient sound system if it exists, else none. *Tests:* scenarios for the real NPCs, a seeded crowd (same seed, same
frames), `studio godot world`. *Docs:* `design/characters.md`.

**7. Hidden details and the pass.** Three small things that reward looking (a cable that ends in a hand-made plug,
a child's drawing on a shutter, a dead sign with one lit letter), then the frame sheet: the four fixed cameras, the
screenshot tests marked, frame time and triangle count against budget, in `world/market-town.md`. Launch the game
with `studio play --fast` and give the user the route: arrive, walk to the market, stand at the stall in the rain.

**8. The verdict, and the kill branch.** The user says yes or no. A yes closes this plan and starts Phase C (the
town blocked out grey), with the corner as the standard. A no writes an ADR with the specific failing frame and one of
three changes: restyle the kit (flatter, more graphic, stronger palette), source and retopologise better models, or
paint over more of the surfaces (decals, trim sheets). The town is not built on a failed corner.

## Parallel work
Steps 3, 4 and 6 touch different files (house kit, props, characters) and may run as separate sessions once step 2 is
walked. Step 5 touches the shared scene setup and runs alone. Steps 0, 1 and 2 are sequential. Never two writers on
`street_corner.gd` or the live market's map file.

## Risks
- **Moving the market breaks quests, routes, tests at once** (the places plan's finding). Containment: keys not
  coordinates, the grey step, the old-save scenario, one diff review.
- **Two storeys occlude the gameplay camera.** The vision flags it as untested. Step 3 tests it at the game camera and
  the fade is the first fix; a lower pitch or a cutaway shader is the second.
- **Light budget.** Many small lights are the cheapest way to get "evening" and the most expensive to render; step 5
  caps and falls back instead of discovering the cost late.
- **The kit still looks like programmer art.** This is what the phase tests. The reasons are listed in step 8.
- **Scope pull.** The Cokeworks and Pleasant Acres passes, the City, and anything not in this corner go to
  `backlog.md` (WIP limit; strategy D5: at most two active plans).
- **No GPU in the remote session.** Looks and frame time are measured on the user's machine; a remote run proves only
  that it compiles, loads and passes the checks. Say so in each step's log.

## Out of scope
Interiors you can enter, a day cycle, new skills, quests, audio beyond what exists, the UI skin, the City and the other
two towns, tooling beyond a named blocker (strategy D6).

## Done when
The four fixed cameras pass the five screenshot tests, the corner holds 60 fps at the budgets, `studio check` and
`studio check --godot` are green on the merged tree, and the user, standing in it, says "that is our game".

## Checking
Per step `studio check --changed`; steps 2 and 5 also the full `studio check --godot`. Review the diff of step 2.

## Log
- 2026-12-21 Proposed, after the foundation reset named Phase B next (`strategy.md` section 4).
- 2026-12-21 Step 0 done: main merged into the art branch (3 commits), `studio check` and all 12 `studio check --godot` steps green on the merged tree.
- 2026-12-21 Step 1 done: the acceptance sheet is `world/market-town.md` > Phase B acceptance sheet (four cameras, the five tests with the accent test measured, the numbers) with a baseline shot of the live market. Camera angles for C2 to C4 are first guesses, to be fixed in step 2.
- 2026-12-21 Step 2 started, stopped at the review gate: the blueprint corner is about 72 x 65 m, the whole live market only 77 x 32 m plus a canal quay, so it cannot be dropped in. Three places for it are drawn in `world/phase-b-corner-options.png` (A west junction, B east plaza, C canal quay); the choice is the user's. Nothing in the area scene or maps changed.
- 2026-12-21 Step 2 built after the user chose site A (west junction): 26 nodes moved and 2 removed in `outskirts.tscn` (plus one quay lamp in `junction.tscn`), 40 loose dressing nodes cleared, maps re-exported; `server/tests/market_corner.rs` written first (5 tests, failed on the old layout, pass now); `content-check --layout`, `world-doctor`, `studio check` and `studio check --godot` green. Departures from the blueprint (13 m corridor, 4 m lane, no fence) are in `world/market-town.md` > The live corner, grey. The user walks it before step 3. Not looked at in motion: only two still shots.

