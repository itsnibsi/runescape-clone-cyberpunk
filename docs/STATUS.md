# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Art-direction reassessment** on branch `art-direction-reassessment` (`plans/2026-12-20-art-direction.md`, in progress):
  the neon salvage frontier, three technology layers, the palette, faction visual families and the recovered-OS UI
  framing are written into `world/art-direction.md` and the docs that carry them; the Phase 1 reference sheet and
  seven visual boards are `world/art-direction-references.md` and `art-direction-board*.png`; the salvage-tech kit has
  26 models in `client/models/salvage/`; the Phase 2 pilot frame pass is in (`dev/street_corner.gd`): cold base light,
  dark windows, caged work lights, the stall moved, the generator pair, seams-only substation cyan, cable bundles,
  roof tech, mast and signs, with the before/after in `world/market-pilot-before-after.png` and the test verdict in
  `world/market-town.md` > The pilot pass. Then re-planned the corner on real street logic after your note that it
  was too crowded: the blueprint `world/blueprints/market-square.svg` (streets, frontages, market row with aisles,
  a fenced utility compound, cables, section A-A) and the pilot scene rebuilt to it, then validated by a
  `--check` clearance harness (22 rules) and a `--plan` top view after notes on lamps, puddles, smoke, frontage and
  cables. The live market is not re-laid yet.
- **The market town is in the game** (`plans/2026-12-16-first-street.md`, status playtest; `::tele market`), Pleasant Acres
  and Cokeworks are in the same art style, and most of the vision's "deciding what to do tonight" is built: skill ladders,
  pinned goals, quest marks (grey when you lack a level), a journal that says what you miss, "your life so far".
- **Abilities can be left on automatic** (`plans/2026-12-16-auto-abilities.md`, status playtest): right-click one on the bar.
- New to try: the world map (`M`), search in the bank, Settings > Graphics, the pointer changing over dogs, people and loot.

## Waiting for you
- **Look at the Lantern Stair** (`::tele undercroft`, then walk east to the Stall Court, `world/city/sectors/s1-tenements.md`): landmark C is in, the old shacks are gone from sector 1's courts, stalls and benches follow the brief. Judge the stair's look and scale. All its new props are in too, and sector 1 is a workbench set: `& $env:GODOT --path client res://workbench.tscn -- --set=sector1.json`, then Walk (no server). Not committed.
- **Play Phase A of `plans/2026-12-20-city-properly.md`** (`::tele city`, launch twice, even two at once): the freeze should be gone, the City should look and run as before. Then approve Phase B (sector briefs and reference sheets, sector 1 first). Not committed.
- **Play the new City** (`world/megacity.md`): `::tele city`, zoom in to look up. The whole Axis, textured, with sky traffic, monorail,
  people, shops and sounds. Judge scale, look, sound and speed; names and lines are yours to replace. Not committed.
- **Walk under the underpass and ride over it** (`plans/2026-12-20-underpass.md`, playtest): `::tele -100 40` and walk through the cut; `::arrive` and watch the tram climb the embankment. Judge the look, the ramps and the cut.
- **Re-judge the market pilot and Brakeman's Cross** (`plans/2026-12-20-places-in-order.md`, in progress): step-0 fixes are in — board moved to the crossing, cart is now a full-size car, intro shot 2 shows the solar field, market stalls/lamps moved to the edges. Cokeworks and Pleasant Acres follow once you pass them.
- **Read `world/art-direction.md`, `art-direction-references.md` and the boards (`art-direction-board*.png`)**: the look, its references and six visual boards; the market-town pilot waits on your yes.
- **Watch the new intro**: `::arrive` in chat (or make a character). Out of the tunnel, past the solar field at Array
  Halt, into the junction by tram car; `Space` skips. Judge the pace and the camera moves. (`plans/2026-12-17-intro-shots.md`, playtest)
- **Walk west. It's built now, not grey.** `::tele solar`, `lastlight`, `parliament`, `grainhold`, `greenhouse`, `sheep`, `siding`,
  `portal`, or take the Line from a departures board once you have found the stop. Judge the look, the distances and the placeholder
  names and lines. Nothing from that night is committed. (`plans/2026-12-16-grainlands.md`)
- **Try the new dev commands** (`plans/2026-12-16-dev-commands.md`, playtest): `::reset`, `::save`/`::load`, `::god`, `::speed 10`; `::help` lists them.
- **Try the rendering modes** (`plans/2026-12-16-render-modes.md`, playtest): `Esc` > Settings > Developer, or `::view wireframe` in chat.
- **Play with the new settings** (`plans/2026-12-16-settings-rework.md`, playtest): `Esc` > Settings > Graphics. Should film colours or light in the air be part of High?
- **Brakeman's Cross is being rebuilt from its blueprint** (`plans/2026-12-16-places-from-blueprints.md`); models are in (track, crossing, dock, cargo, buildings), departures board now at the crossing; hidden details and frame time next, then Cokeworks.
- **Play it**: walk east to the market, fight a dog with one ability on automatic, open a skill, pin a goal. What feels wrong?
- **Die on purpose** (`plans/2026-12-16-death.md`, playtest): check the bill and countdown, then buy your things back from the Finder in the market.
- **Look at `design/grind.md`**: every skill runs out of new unlocks at level 15. What should come at 25, 40, 55, 70?
- **Pick the haze**: as it is, or pushed back (`HAZE_FROM` 28 to 50, `HAZE_TO` 170 to 215 in `world_view.gd`). I lean pushed back.
- **Try `::jump` a few times in a row.** You saw a freeze before the animation; it did not reproduce in a measured run.
- **Placeholders that are yours to replace:** the City's people, stall and building names and lines, the station "The City"; townsfolk and dog names and examine lines, NPC role words, the first chat
  line a new character gets, the arc's place and shape. See the top of `decision-log.md`.
- **In progress:** `plans/2026-12-15-client-performance.md` and `plans/2026-12-15-departure-notice.md`: landings now measure at the 33 ms budget (one frame of 35 in six jumps); they need your eyes. Per-square renderer budgets are in `map_export -- --check`.

## Open branches
- `bloombench_actionable_plans` is checked out in an Antigravity worktree under `~/.gemini` (local copy only; origin copies deleted).

## Known debt (worth a session each; details in `backlog.md` > Code quality)
- 67 unchecked numeric casts in shared and server (`clippy::cast_possible_truncation`, `cast_sign_loss`): audit
  the item, XP and coordinate ones first.
- 434 untyped GDScript loop variables; then make `untyped_declaration` an error.

## Open questions for the user (lore and naming are the user's call)
- Final game title: still in progress (Rustbloom placeholder, Ashgrid, Lowlight, Afterlight); trademark and Steam check needed.
- Region, place and faction names: decided per region as each is built.
- Decided 2026-12-15: currency "Scrip"; no skill goes past 99; no membership or free-to-play split.

## Last session
Ran the Phase 2 pilot-frame pass on the market look test (`dev/street_corner.gd`): cold base light and asphalt
ground, dark windows, caged work lights, seams-only substation cyan, three-strand cable bundles, roof tech, mast
and signs; retuned the salvage wrappers' lights so the live market benefits too. Then, on your note that the
layout was a jumbled mess, re-planned the corner as a real street corner: `world/blueprints/market-square.svg`
(6 m carriageway, market footway, a market row with a 2.1 m aisle, a fenced utility compound with one gate,
power following the frontage, lamps on the kerb, a section A-A and planning notes) and rebuilt the pilot scene
to match. Before/after: `world/market-pilot-before-after.png`; the reasoning and test verdict:
`world/market-town.md`.
