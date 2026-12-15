# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-8 and 11 are done for now (you signed off Quest Lab, `::show ui`, replay and
  traces, the Trace tab; I reviewed the UI widgets: static factories, no per-frame cost, used by five panels). The dev tools
  overhaul is finished (bookmarks, `::hit`/`::hurt`/`::heal`/`::effect`/`::clear`/`::help`, `--wait`/`--cam`/`--seed`/`--no-ui`/`--only`,
  `studio godot arena`). What each plan left out is in `backlog.md` > Tools.
- **Open:** 9 World Doctor (built: anchors, `studio world-doctor`, World tab), 10 Worldsmith (hierarchy, client-frame profiler),
  12 Simulation Lab (seeded runs, progression); each has its first slice built.

## Waiting for you
- **Next session:** build `plans/2026-12-15-worldsmith-palette-and-layers.md` (approved, not started): palette mode toolbar, Erase mode, doctor markers in the 3D view, height and chunk debug layers.
- **Play check** of the Jig **World** tab (F5 not needed): `Run World Doctor`, then select a row (the real maps are clean, so to see a row, wall in an object in an area scene or run the Rust fixtures). `plans/2026-12-15-world-doctor-anchors.md`; 4b (hierarchy, layers, client profiler) is next, as its own plan.
- Play check of the new dev commands: `::mark`/`::tele <mark>`, `::hit`, `::hurt`, `::effect`, `::help mark`; and `studio godot arena <abs.png> "--cmd=::spawn feral_dog"`.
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
Closed the finished Jig plans; built dev tools steps 3-5, authored anchors (`content/anchors.toml`), `studio world-doctor`
(follows ladders and stairs), the Jig World tab, and auto-export of maps on saving an area scene. Plan 4b slice 2 is approved
but not started. Still waiting on your play check of the World tab and of the new dev commands.
