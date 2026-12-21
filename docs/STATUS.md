# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.
Direction and rules: `strategy.md`. Everything that waits on you: `playtest.md` (one list, about 30 minutes).

## Now
- **Phase A of the roadmap is done** (`strategy.md` section 4): checks green on the merged tree (fmt, clippy, about 1,000
  tests, content-check, and all 12 Godot steps of `studio check --godot`), server tick measured and 3x faster at 500
  players (`tech/performance.md`), numeric casts enforced workspace-wide (`tech/cast-audit.md`), progression ladders
  to 99 for the four non-combat skills (`design/progression-ladders.md`).
- **Next is Phase B: one street corner at final standard** (`world/market-town.md`, `vision.md` Part 2). Everything
  else waits for its pass test. The market town, Pleasant Acres and Cokeworks are in the game and playable.
- **Art direction and the City are merged in** (branch `art-direction-reassessment`): the neon salvage frontier
  (`world/art-direction.md`), the 26-model salvage kit, the market pilot corner and its blueprint (`dev/street_corner.gd`,
  `world/blueprints/market-square.svg`, a 22-rule `--check`), the underpass, and the City with sector 1's landmark
  (`plans/2026-12-20-city-properly.md`). The live market is not re-laid yet. Phase B's plan is
  `plans/2026-12-21-phase-b-street-corner.md` (proposed).
- Active plans (at most two): the market town street (`plans/2026-12-16-first-street.md`) and client performance
  (`plans/2026-12-15-client-performance.md`). Others in `plans/` are in `playtest`; they default-accept after 7 days.

## Content volume (the game is this; `cargo run -q -p content-check` prints it)
86 items, 62 NPCs, 264 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 64 map squares, 4 non-combat skills (plus
5 combat). Hours to 99 with the best method open: Salvaging 118, Fishing 118, Cooking 59, Fabrication 50.
The vision wants 8 skills, a boss, a real arc and about 15 to 30 hours; the gap is quests (3) and skills (4 of 8).

## Waiting for you
Nothing blocks the work. `playtest.md` has the ordered route and a default for every item.

## Open branches
- `claude/foundation-reset`: this session's work (not pushed: the Claude GitHub App is not installed on the repository).
- `bloombench_actionable_plans` is checked out in an Antigravity worktree under `~/.gemini` (local copy only; origin copies deleted).

## Known debt (worth a session each; details in `backlog.md`)
- 434 untyped GDScript loop variables; then make `untyped_declaration` an error.
- Fabrication gear and the new tool tiers have no art of their own (`design/art-wishlist.md`).
- Three models reach past their footprint and carry allowances in `client/addons/map_export/model_check.gd`.
- Order spam (500 players ordering every tick) still costs 43 ms, mostly pathfinding (`tech/performance.md`).

## Open questions for the user (each has a default; work does not wait)
- Final game title: Rustbloom stays a placeholder (Ashgrid, Lowlight, Afterlight considered); trademark and Steam check needed.
- Region, place and faction names: placeholders, logged in `decision-log.md`.
- Decided 2026-12-15: currency "Scrip"; no skill goes past 99; no membership or free-to-play split.
- Decided 2026-12-21 (reversible): finish a single-player game first (`strategy.md` D1).

## Last session (2026-12-21, the foundation reset)
Found and fixed four stale Godot smoke tests and a map check (all failing on the committed code); added
`studio check --godot` and `studio play --fast`; enforced cast lints (five real defects fixed); measured and sped up the
server tick; rebuilt the skill ladders; wrote `strategy.md`, `playtest.md` and new working rules in `CLAUDE.md`. Not
verified here: how anything looks or feels (no GPU), client frame rate, Windows and macOS. Nothing pushed.
