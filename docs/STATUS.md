# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **The market town is in the game** (`plans/2026-12-16-first-street.md`, status playtest): houses line the road east from
  Brakeman's Cross into a street and a market square (`::tele market`), with townsfolk, rain and the arc on the horizon.
  Cokeworks has real-scale ovens and chimneys, works sheds and a water tower. All from `tools/blender/town_kit.py`.

## Waiting for you
- **Walk it**: from the start, head east down the road. What is wrong, ugly or in the wrong place?
- **Placeholders that are yours to replace:** townsfolk names, their examine lines, the arc's place and shape. See the top
  of `decision-log.md`.
- **In progress:** `plans/2026-12-15-client-performance.md` (steps 1 to 4 built, arrival spikes and budgets left).
- **In progress:** `plans/2026-12-15-departure-notice.md` (steps 1 to 4 built; step 5, the route measurement, is left).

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

## Last session (2026-12-16)
Wrote the vision with you, then worked alone: playtest fixes, interest radius 40 (ADR 0029), Phase 0 review, the first-street
plan, the station end, houses round the Brakeman's Cross square, Cokeworks, four trading market stalls. Nothing pushed.
Next, not started: skill ladders (click a skill in `skills_panel.gd`; unlock data already reaches the client), then the life record.
Note: adding wandering NPCs changes seeded rolls, so scenario tests must not depend on a lucky seed.
