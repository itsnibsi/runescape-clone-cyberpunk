# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-8 and 11 are done for now (you signed off Quest Lab, `::show ui`, replay and
  traces, the Trace tab; I reviewed the UI widgets: static factories, no per-frame cost, used by five panels). The dev tools
  overhaul is finished and signed off in play (bookmarks, `::hit`/`::hurt`/`::heal`/`::effect`/`::clear`/`::help`, `--wait`/`--cam`/`--seed`/`--no-ui`/`--only`,
  `studio godot arena`). What each plan left out is in `backlog.md` > Tools.
- **Worldsmith slice 2 is done and signed off** (`plans/done/2026-12-15-worldsmith-palette-and-layers.md`): palette toolbar,
  Erase (ray-picked, highlighted, one undo step), World Doctor markers in the 3D view, `::show height|chunks`.
- **Worldsmith (item 10) is done and signed off** (slice 3: searchable hierarchy dock with Frame, `studio godot route` client-frame
  profiler, six starter templates; `plans/done/`).
- **World Doctor (item 9) is done** (play check confirmed). **Open:** 12 Simulation Lab (seeded runs, progression); its first slice is built.

## Waiting for you
- **Next:** Simulation Lab (item 12) is the only open Jig item. Slice 2 (`plans/2026-12-15-sim-progression-lab.md`: progression lab, material chains, quest grind, `studio sim verify`) is built and waits for your check.
- `decision-log.md`: calls I made while you were away; reverse any you disagree with.
- Still proposed: none.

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

## Last session (2026-12-15)
Built Worldsmith slice 3 and you signed it off: hierarchy dock (search, group filters, multi-select, delete, keep as template, Frame),
`studio godot route` plus `bench-route --both`, template rename/delete and six starters (`starters.gd`). The profiler found client
frame spikes on square arrival (135-414 ms; `backlog.md`), which you chose to leave. Also fixed an empty-surface error in the height
overlay. The relay mast selection box is unexplained and left. Nothing half-way.
