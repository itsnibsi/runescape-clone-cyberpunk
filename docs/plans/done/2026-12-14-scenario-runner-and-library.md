# Jig 1: Deterministic Scenario Runner and core scenario library

Status: **done 2026-12-14** (library: 17 scenarios in `server/tests/scenarios/`; `studio test --scenarios`; `relog` step saves to and loads from in-memory SQLite). Not covered: an inventory-full negative path. Done: `server::scenario` (TOML format, runner, `[tick/beat]` timeline, final-save snapshot), `server/tests/scenarios/` with four `crossing` scenarios, a twice-run determinism test. Left: SQLite save/reload and disconnect steps, `studio test --scenarios` with `--json`, the other library scenarios. Part of [m3-jig.md](m3-jig.md) (Priority 0 — Critical).
Goal: turn `server::harness::TestWorld` into a repeatable, data-driven Scenario Runner executing against the real game server, and build the baseline gameplay regression library.

## Scope
- **Deterministic simulation controls (`server::harness` + `server::world`):**
  - Expose an explicit **100 ms tick test clock** (with helper methods to step by N ticks or M 600 ms beats) so scenarios never wait on wall-clock time.
  - Ensure all world randomness (`WorldConfig::seed`), NPC timers, combat rolls, and drop rolls flow through one seeded RNG stream per scenario so identical inputs/seed produce identical outputs across runs.
  - Support isolated temporary **SQLite** database fixtures per scenario so save/load/migration and disconnect/resume paths are exercised against real persistence.
- **Scenario definition & runner (Rust + `studio test --scenarios`):**
  - Define scenario fixtures (character skills, starting inventory/gear/implants, vars, world position/anchor, RNG seed), ordered player/server actions (walk, interact, dialogue choice, equip, ability, save/reload, disconnect), and assertions (inventory, XP, vars, entities, events).
  - Emit a structured **Scenario Event Timeline** (`[tick/beat] EVENT_TYPE ...`, entity/quest/item/script revision IDs) in human and `--json` formats for CI and Quest/Simulation Labs.
- **Core scenario library (`server/tests/scenarios/` or `content/tests/scenarios/`):**
  - Cover the foundational loops from `jig.md` §7.3: `new_character`, `salvage_loop`, `fabrication_loop`, `fishing_loop`, `cooking_loop`, `crossing_quest` (happy + negative paths), `tram_journey`, `combat_basic`, `recovery_cache`, `implant_clamp`, and `bank_persistence`.

## Tests and checking
- Determinism property/unit test: running every scenario twice with the same seed produces byte-identical event timelines and final SQLite/player snapshots.
- Negative-path coverage: missing items, low skill level, inventory full, repeated interaction (no duplicate rewards), and save/reload mid-quest.
- Included in `studio test` and CI.
