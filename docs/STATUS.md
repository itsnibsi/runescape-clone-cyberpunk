# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Toward the market town** (`vision.md`, proposed milestone). Phase 0, the review, is written: `world/review-2026-12-16.md`.
- **Phase 1 has a first look test:** a walkable street corner at real scale, in the rain, outside the game
  (`world/market-town.md`). Built from `tools/blender/town_kit.py`. Waits for your verdict on the look.
- No plan for the milestone is approved yet. Jig is closed (`plans/done/m3-jig.md`).

## Waiting for you
- **Walk the street corner** (command at the top of `world/market-town.md`): is this the look?
- **Approve or change:** `plans/2026-12-16-first-street.md` (the first real street, and where it goes). Decided already:
  the three existing places become the town's edges.
- **Try in play:** people visible at 40 m, trees fading over fights, the softer starter dog, ability names, heaps giving as
  you salvage. The calls made without you are on top of `decision-log.md`.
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
Wrote the vision with you, then worked alone overnight: playtest fixes, `::shot` dev command, the Phase 0 review, the Blender
kit and walkable street corner, interest radius 15 to 40 (ADR 0029). Full `studio check` passed on the radius change; nothing
pushed, nothing half-way. Seen once: `gear_is_seen_by_others_and_survives_a_server_restart` timed out under a full parallel
run, then passed alone and in the next full run. Next: your verdict on the look, then a plan for the first real street in game.
