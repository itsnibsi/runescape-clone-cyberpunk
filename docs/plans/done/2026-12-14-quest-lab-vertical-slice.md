---
status: playtest
milestone: m3
depends: []
updated: 2026-12-15
---
# Jig 2b: Quest Lab & the Level Crossing vertical slice

Status: Built and tested; waits for your sign-off in play. Follow-ups parked in the backlog.
Goal: deliver the **Level Crossing vertical slice** (Jig proposal §13–14) — structured quest metadata, read-only Quest Graph visualization, Quest Simulator, event timeline, and safe script hot reload.

## Scope
- **Quest representation & metadata (`content/data/quests/*.toml` + `shared::content` + `server.d.luau`):**
  - Keep authoritative Luau scripts and persisted `i32` vars in SQLite (no save/schema change).
  - Auto-imply `var.<key>` (synced `i32`) in `shared::content::load` when `[quest.<key>]` omits `var`, eliminating manual `[var.*]` boilerplate for standard quests while keeping explicit `var` optional for multi-var quests.
  - Add optional named stage maps `[quest.<key>.stages]` (e.g. `not_started = 0`, `appealing = 2`, `handed_over = 4`) plus journal header metadata (`region`, `difficulty`, `length`, `requires` — completing the parked journal rework from `done/2026-12-14-combat-xp-quest-interface.md`).
  - Generate typed stage constants into `server.d.luau` (`Stage.crossing.appealing`), and validate in `content-check` that every `log`/`steps`/`done` `at` value matches a declared stage.
  - Ship `content/scripts/server/shared/quest.luau` (`Quest.bind` + clean stage-handler dispatch table) alongside Luau conventions (`--!strict` via `.luaurc`, dialogue vs progression separation, idempotent transitions, authoritative checks).
- **Quest Lab tab in Jig:**
  - **Read-only Quest Graph:** automatically built from quest TOML stages/steps/done + static Luau references (`on_npc`, `on_object`, stage-handler tables, `has`, `level_of`, `exchange`) + recorded simulator transitions (no separate visual quest engine). Clicking a node jumps to its TOML/Luau line.
  - **Quest Simulator & Dialogue Preview:** configure a character fixture (levels, inventory, starting stage, RNG seed), run happy/negative scenarios against `studio` / `TestWorld`, and step through dialogue choices, skill checks, and inventory/var deltas live.
  - **Timeline & Luau budget telemetry:** display the executed event sequence (`QUEST_STARTED`, `DIALOGUE_OPENED`, `CHOICE_SELECTED`, `SKILL_CHECK`, `QUEST_COMPLETED`), script execution duration, interrupt budget usage, and errors.
  - **One-click Playtest:** launch local dev client + server at the quest's starting anchor with the selected fixture.
- **Safe script hot reload (`server::script::Reloader`):**
  - Track script revision IDs; do not swap code underneath a suspended dialogue coroutine mid-conversation (finish/reset cleanly at safe boundaries).

## Tests and checking
- Vertical slice acceptance on **The level crossing** (`crossing`) and **Mara's count** (`errand`): happy path, missing item, insufficient Salvaging (< 5), both endings (4 and 5), pay-then-appeal (6→2), repeated interaction (no duplicate 120 Scrip), and save/reload mid-quest.
- `server::script` unit test verifying suspended coroutines are not corrupted across `::reload`.

## Log
- 2026-12-15 (status before the spring clean): **approved 2026-12-14, in progress.** Done: stage maps, journal metadata, implied var, `Stage.*` constants and typings (`log`/`steps`/`done` values checked against stages). `shared/quest.luau` (`errand` uses it), reload now waits for open conversations (`script_revision`). Slice acceptance scenarios for `crossing` and `errand` are in `server/tests/scenarios/`; both quests use `Quest.bind`. Quests tab in Jig (`quest_lab.gd`): graph from `studio quest-graph`, script sites, scenario runs with a quest-event timeline and script cost, playtest on a stage (`--cmd=`). Runs also draw amber arrows for the stage moves they made (this session). Parked in `docs/backlog.md` (2026-12-15): saving a run as a scenario file, a fixture editor, a fuller playtest fixture. Left: your sign-off in play (briefly tried 2026-12-15: scenarios ran, stage blocks showed). Part of [m3-jig.md](m3-jig.md) (Priority 0 — Critical). Depends on `2026-12-14-scenario-runner-and-library.md` and `2026-12-14-content-layout-and-explorer.md`.
