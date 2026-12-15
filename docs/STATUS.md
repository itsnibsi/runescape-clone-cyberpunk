# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/done/m3-jig.md`): closed; all twelve items signed off in play. What each plan left out is in
  `backlog.md` > Tools. Latest: Simulation Lab slice 2 (`studio sim progression <skill>`, `--for quest.<key>`, `verify`; `plans/done/`).
- No milestone is open. The next one is your call.

## Waiting for you
- **Next:** choose what follows Jig (the next milestone, or a Simulation Lab slice: ability bar and adrenaline, or the `Sim` tab).
- **In progress:** `plans/2026-12-15-client-performance.md` (approved; steps 1 to 4 built, arrival spikes and budgets left; needs your look in play).
- **In progress:** `plans/2026-12-15-departure-notice.md` (approved; steps 1 to 4 built, you tried `::jump`: a freeze on later jumps is in the backlog; step 5, the route measurement, is left).
- `decision-log.md`: you reviewed it this session; nothing pending.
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
Built and you signed off Simulation Lab slice 2: turn lengths and gather/burn chances moved to `shared`; `studio sim progression`
(turns and minutes per level, material chains, quest skill checks) and `studio sim verify` (5-sigma check of seeded kills and gather
turns against the labs; it caught a deliberately skewed drop roll). (`studio check --changed` "nothing to check" looked into: not a bug, it was a clean tree.) Nothing half-way.
