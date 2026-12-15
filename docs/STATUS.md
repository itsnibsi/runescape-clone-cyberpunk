# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-8 and 11 are done for now (you signed off Quest Lab, `::show ui`, replay and
  traces, the Trace tab; I reviewed the UI widgets: static factories, no per-frame cost, used by five panels). The dev tools
  overhaul is finished (bookmarks, `::hit`/`::hurt`/`::heal`/`::effect`/`::clear`/`::help`, `--wait`/`--cam`/`--seed`/`--no-ui`/`--only`,
  `studio godot arena`). What each plan left out is in `backlog.md` > Tools.
- **Worldsmith slice 2 is done and signed off** (`plans/done/2026-12-15-worldsmith-palette-and-layers.md`): palette toolbar,
  Erase (ray-picked, highlighted, one undo step), World Doctor markers in the 3D view, `::show height|chunks`.
- **Open:** 9 World Doctor (built), 10 Worldsmith (slice 3 left: searchable hierarchy dock, client-frame profiler, named
  templates), 12 Simulation Lab (seeded runs, progression); each has its first slice built.

## Waiting for you
- **Next:** a plan for Worldsmith slice 3 (`plans/2026-12-14-worldsmith-editor-and-profiler.md` has the outline), or Simulation Lab: your pick.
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
Built Worldsmith slice 2 and you signed it off: palette mode toolbar (no shortcut keys), Erase with ray picking, highlight and
tooltip, doctor markers (a gizmo on the area root), and the `height` (fixed colour scale plus contours) and `chunks`
(streaming state, coordinates on the ground) overlays. Gotchas: scripted edits to CRLF files silently missed (check the diff);
`studio godot plugin` needs the editor closed. Nothing half-way; the plan is in `done/`.
