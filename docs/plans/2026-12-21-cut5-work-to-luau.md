---
status: playtest
milestone: m4
depends: [2026-12-21-cut4-combat-to-luau.md]
updated: 2026-12-22
---
# Cut 5: gathering and making as a work-loop script

Status: approved 2026-12-21 (Make window message stays as it is); all steps done, waiting for your play check. Touches the protocol and the Make window, so it was yours to
approve. Cut 5 of `2026-12-21-rework.md`, ADR 0032 section 6. No save compatibility needed. Stands on cut 4's runs,
`wait_ticks`, `interrupt`, formulas and the combat scripts as the pattern.

## Goal
The engine keeps *who is busy with what until interrupted*; the rules of salvaging, fishing, cooking and fabricating (the
level and tool checks, the chance of a catch or a burn, the item and XP) are Luau modules reading free def fields.
Test: a new resource, recipe or skill (a stat, a node with `data`, a recipe) is TOML only.

## What it replaces (measured)
`world/skills/` 800 lines (`work.rs` the turn clock, `make.rs` the Make window and exchange, one file a skill),
`shared/src/skills.rs` (`gather_chance`, `burn_chance`), `gather_tests` 337, `make_tests` 496, `skills_tests` 233, and the
typed `gather` and `recipe` fields in defs; `sample_gather` for `tools/sim verify`.
Not touched: stats and XP storage (cut 3), the bank and shops (cut 6), the Make window's looks (cut 8).

## Design
- A busy state stays an engine primitive: `Player.work` becomes a **run** owned by the player (`work:<option>`), so
  walking away, combat, teleports and death end it through `interrupt` instead of 11 hand-written `work = None`.
- New event `work:<def or *>` raised when the player reaches a target with a work option (`Salvage`, `Fish`, `Cook`),
  `{ actor, target, option }`; the handler loops: check, `wait_ticks(turn)`, roll `chance`, `exchange`, `add_xp`,
  `message`. Needs resolution by `*` on objects and NPCs (cut 2's deferred item) so one module serves every node.
- New verbs: `animate(kind)` (the `Working` message: the client's animation and progress), `tool(item)` as a check over
  inventory and worn (or `has` with two containers), `inventory_full()`/`room(item)`. Turn lengths stay a stat `data`
  field (`turn_beats`, already data).
- Making: recipes are defs with free fields; the window is asked of the script (`recipes(station)`), the choice comes
  back as an event `make:<station>` `{ actor, recipe, amount }`. The protocol messages keep their shape until cut 8.
- Decision for you: **keep the Make window message as it is** (recommended: no client change this cut) or move it to a
  generic data window now (touches the client; waits for cut 8).

## Steps (one commit each; `studio check --changed`, scenarios and Godot smokes at the end)
1. **Goldens first** (risky: XP and item economy). Seeded gather and make runs recorded as items, XP, messages and ticks
   for salvaging, fishing, cooking (with burns) and fabricating; the labs' `verify` numbers. Pass before and after.
2. **Verbs and the work event.** `animate`, `room`, tool check, `work:*`; `*` resolution for object and NPC options.
   Tests: each verb, a handler that gathers once and waits, `interrupt` on walking away.
3. **Gathering to Luau.** `skills/gather.luau` for salvaging and fishing; `Player.work` for gathers becomes a run; the
   spot-moves-on message stays the timer's. Goldens unchanged.
4. **Making to Luau.** cooking and fabricating as scripts; the exchange all-or-nothing (`exchange` exists), burns from
   `chance`. Goldens unchanged.
5. **Delete.** `world/skills/*` (keeping stat XP and the views), `shared::skills`, the typed gather and recipe fields
   (content moves to free fields through a one-time TOML rewrite by script); `tools/sim` and `verify` ask the scripts.
6. **Acceptance.** A new node, recipe and skill with TOML only (a test does it, as in cut 4); `studio check`, scenarios
   (salvage, fishing, ladders), Godot smokes; a play check by you.

## Risks
- Item and XP drift. Mitigation: step 1 goldens, the existing scenarios (`salvage_loop`, `fishing_loop`, the ladders).
- Many ends of work (movement, combat, death, rides) each cleared `work` by hand. Mitigation: the run's `interrupt`
  replaces them in step 3; each site is listed and removed with its test.
- Client progress and animation depend on the `Working` message. Mitigation: `animate` emits the same one.

## Out of scope (to `backlog.md`)
Depleting resources, new skills or content, the generic container message and data windows (cut 8), banks and shops (cut 6).

## Checking
Light checks per step, `studio check --changed` per commit, full `studio check`, `studio test --scenarios` and the Godot
smokes at step 6, then one play check by you (salvage, fish, cook, make, walk away mid-turn, full pack).

## Log
- 2026-12-21: approved (Make window message stays). Step 1 done: `world/work_golden_tests.rs` records seeded salvaging, fishing, cooking (burns) and fabricating runs and the two chance tables from the Rust rules.
- 2026-12-21: step 2 done: `work:<object or npc key|*>` event and the work run (owned by the player, ended by `end_work` on a new order or a fight, or when its target goes), verbs `animate`, `room`, `tool`, and `*` for `on_npc`/`on_object`. Raised only when a script is bound; with none the Rust turn clock still runs, so goldens are untouched. `work_event_tests.rs`.
- 2026-12-21: step 3 done: `skills/gather.luau` salvages and fishes (checks, chance, item, XP, record, full-pack stop); lines and turn length are stat `data` (`start`, `got`, `turn_beats`). The work event carries `gather` (the scene's numbers as keys: a bridge until step 5 moves them to free fields). A test runs the same seeded world on the Rust clock and on the script, over seven cases, and they match message for message, tick for tick, with XP and the record. With scripts bound (the shipped game) the Rust turn clock no longer runs for gathers; it stays only for script-less test worlds until step 5.
- 2026-12-21: fixed a step 3 bug: a gather run outlived a teleport, a tram ride and a spot moving on, and a hit pulled a player at work into a fight. `end_work` is now the one way work stops.
- 2026-12-21: step 4 done: `skills/make.luau` cooks and fabricates through the `make:<station>` event (a work run; `recipe` carries the numbers until step 5), new verb `fits`, shared `words.luau`. A turn's items, XP and record are one save, audited `craft` or `gather`. The window is still opened by the engine (`makes`, `only_use`, `make_problem` read the typed recipes); step 5 has to replace those. A parity test runs 16 stories on the Rust clock and on the script: same messages, windows, saves and ticks.
- Step 5 note: the golden `digest` values include the Rust turn clock, so they will change when it is deleted; messages, items and XP must not.
- 2026-12-21: step 5 done: the Rust turn clock, `shared::skills` and the typed gather and recipe fields are gone. What a thing gives is `data.gather`, a recipe is `[recipe.*.data]`, both read by scripts with `def` (which now covers recipes) and by the engine through `shared/src/content/work.rs`. The Make window's plumbing is `world/station.rs`; an ingredient used straight on a station raises `make` with `direct`, so a refusal just leaves the window open, as before. `sim` asks the scripts for both chances; `sim verify` no longer samples gather turns, since there is no second implementation to drift from. The parity tests now hold the scripts to fingerprints recorded from the Rust clock; goldens' item ids and digests were recorded again, with messages, ticks, counts and XP unchanged. Reloading scripts no longer leaves a worker shown as busy.
- 2026-12-22: step 6 done: a gathering skill, a making skill, a node, a station and a recipe from TOML alone work under the shipped scripts (`acceptance_tests.rs`); `studio check`, scenarios and Godot smokes pass. A new skill has no icon, blurb or cursor picture in the client (backlog).
