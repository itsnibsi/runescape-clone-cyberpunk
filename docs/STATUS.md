# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Art-direction reassessment** on branch `art-direction-reassessment` (`plans/2026-12-20-art-direction.md`, in progress):
  the neon salvage frontier, three technology layers, the palette, faction visual families and the recovered-OS UI
  framing are written into `world/art-direction.md` and the docs that carry them; the Phase 1 reference sheet and
  seven visual boards are `world/art-direction-references.md` and `art-direction-board*.png`; the salvage-tech kit has
  started: 26 models in `client/models/salvage/`, `object.salvage_*` in content, boards `art-direction-board-salvage*.png`;
  the first live salvage pass is in the market (14 objects, lit) and the composition study is
  `world/pilot-street-before-after.png`.
- **The market town is in the game** (`plans/2026-12-16-first-street.md`, status playtest; `::tele market`), Pleasant Acres
  and Cokeworks are in the same art style, and most of the vision's "deciding what to do tonight" is built: skill ladders,
  pinned goals, quest marks (grey when you lack a level), a journal that says what you miss, "your life so far".
- **Abilities can be left on automatic** (`plans/2026-12-16-auto-abilities.md`, status playtest): right-click one on the bar.
- New to try: the world map (`M`), search in the bank, Settings > Graphics, the pointer changing over dogs, people and loot.

## Waiting for you
- **Approve the underpass plan** (`plans/2026-12-20-underpass.md`, proposed): raise the Line on an embankment west of the junction and cut the road under it through the culvert model you approved. Three options to pick in it (crest height, ramp length, where the road goes).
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
- **Placeholders that are yours to replace:** townsfolk and dog names and examine lines, NPC role words, the first chat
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
Turned the 2026-12-20 art-direction feedback into a written reassessment on its own branch: one visual bible
(`world/art-direction.md`), a phased plan, and updates to the world, assets, models, characters, interface, maps,
factions, regions, vision and backlog docs. Then wrote the Phase 1 reference sheet
(`world/art-direction-references.md`) and six visual boards from real textures, icons, in-game shots and Blender
renders of the game's models; revised after feedback to lead with examples. Then built the first 16 models of the
salvage-tech kit in Blender, imported them into Godot and locked their content ids. The market-town pilot is next,
once you approve.
