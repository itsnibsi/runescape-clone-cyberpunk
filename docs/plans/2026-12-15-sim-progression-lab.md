---
status: playtest
milestone: m3
depends: [2026-12-14-simulation-balance-labs.md]
updated: 2026-12-15
---
# Simulation Lab slice 2: Progression Lab and seeded runs

Status: All five steps built; waiting for your play check (run the commands in Checking). Slice 1 (`studio sim combat|loot`, analytic) is built. This slice adds the Progression Lab and a seeded cross-check.
Goal: answer "how long does level A to B take in skill X, and what has to be gathered to get there?" from the real
content and the XP curve, and prove the analytic numbers agree with seeded runs through the real server.

## Steps (one commit each)
1. **Turn lengths into `shared`.** Move `TURN_BEATS` (gather, fishing, salvaging, cooking, fabrication) to one
   `shared::skills` table that the server and `tools/sim` both read. No behaviour change.
   Tests: server skill tests unchanged and green; one test pinning each skill's value. Docs: `system-map.md`.
2. **`studio sim progression <skill> --from N --to N [--json]`.** For each gather and recipe the skill offers at
   a level (from `GatherDef` / `RecipeDef`): success chance (interpolated as the server does), XP per action, expected
   actions and minutes per level, and the best method per level band. Burn rates from `BurnDef`.
   Tests first: known XP-table totals; chance at `level` and `level+20`; a tiny fixture content set with a hand-checked
   answer; `--json` snapshot. Docs: `commands.md`.
3. **Material chains.** For a recipe skill, walk the inputs back to gatherable items (via `GatherDef.item`) and report
   what other skills must supply, and how many of those actions per level (pillar 1: skills feed each other).
   Flags any input nothing can gather or make (a bottleneck or dead end).
   Tests: fabrication and cooking chains against the real content; a fixture with a dead end.
4. **Quest skill-check grind.** `--for quest.<key>`: read the quest's skill requirements and report the time to meet
   them from a given starting build. Tests: one real quest, one fixture.
5. **Seeded cross-check (`studio sim verify`).** Run N seeded kills and N seeded gather turns through `TestWorld`
   and compare to the analytic result within a stated tolerance (fails loud if the formulas and the server drift
   apart). Same seed gives the same report. Tests: determinism, and convergence on a known drop table. Slow, so
   `studio test --scenarios` only, not `check --changed`.

## Risks
- Step 1 touches server skill code, but only constants. No saves, items, economy or protocol: no extra review.
- Interpolating chances must match the server exactly; step 5 exists to catch drift.

## Out of scope (to `backlog.md` > Tools)
Ability bar and adrenaline in the Combat Lab (needs seeded combat runs, its own slice); the Jig `Sim` tab (a UI slice
after the CLI numbers are trusted); Exchange economy simulation.

## Checking
`studio check --changed` per step; `studio test --scenarios` after step 5; spot-run `studio sim progression` on
fabrication 1 to 30 and compare by eye with play.

## Log
- 2026-12-15: step 1: turn lengths moved to `Skill::turn_beats` in shared (server reads it); one pinning test.
- 2026-12-15: step 2: `studio sim progression`; chance formulas moved to `shared::skills` (server calls them); 6 tests.
- 2026-12-15: step 3: `tools/sim/src/chain.rs` material chains in `studio sim progression` (supply turns by skill, bought, dropped, dead ends); 5 tests. Costs gathers at their opening chance (slowest case); supplier's level and tools not counted.
- 2026-12-15: step 4: `--for quest.<key> [--have skill=N]` (`tools/sim/src/quest.rs`, 4 tests). Reads the skill checks out of the quest's `requires` text; only `crossing` has one. A structured field is in the backlog.
- 2026-12-15: step 5: `studio sim verify` and `tools/sim/src/verify.rs`; `World::sample_drops`/`sample_gather` hooks roll through the real code. 38 checks pass; skewing the server's drop pick by 25% makes it fail. Fast (under 3 s), so it runs in `studio check` as a unit test rather than in `--scenarios`. Burns are not rolled (the formula is shared). Status: playtest.
