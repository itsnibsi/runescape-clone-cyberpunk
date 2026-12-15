---
status: done
milestone: m3
depends: []
updated: 2026-12-15
---
# Jig 5b: Simulation Lab — Combat, Loot, and Progression Labs

Status: Done for now (2026-12-15). Slice 1: `studio sim combat|loot`. Slice 2 (`done/2026-12-15-sim-progression-lab.md`): `progression`, material chains, quest skill checks, `verify`. Left out is in `backlog.md` > Tools.
Goal: build quantitative balance and progression analysis tools on top of the real server simulation (`TestWorld` / Scenario Runner) so combat, drops, and skill loops can be tuned with data.

## Scope
- **Combat Lab (`studio sim combat` + Jig `Sim` tab):**
  - Configure character skills, gear, implants, ability bar, target NPC, and encounter rules.
  - Run N seeded encounters through the real server combat/tick loop and report DPS, damage per ability, time-to-defeat, incoming damage, adrenaline generation, cooldown utilization, deaths, and NPC aggro/leash triggers.
- **Loot Lab (`studio sim loot` + Jig `Sim` tab):**
  - Select an NPC drop table and simulate thousands of seeded kills via the real drop resolver.
  - Output observed item frequencies, rare drop rates, expected Scrip/value per kill, variance/extremes, and comparison against declared drop weights.
- **Progression Lab (`studio sim progression` + Jig `Sim` tab):**
  - Analyze XP rates, gather success curves, burn rates, and recipe material chains across skill levels 1–99 (`shared::xp`).
  - Answer: actions/time to target level, material bottlenecks across linked skills, and grind estimates for quest skill checks (economy analysis deferred until the Exchange milestone).

## Explicitly out of scope
- Exchange/market economy simulation (deferred to the Exchange milestone) or client-side combat formulas duplicating Rust rules.

## Tests and checking
- Deterministic tests for Combat Lab, Loot Lab, and Progression Lab confirming identical seeds yield identical reports and Loot Lab frequencies converge within expected statistical bounds on known tables.
- Snapshot tests on `--json` simulation report outputs.

## Log
- 2026-12-15 (status before the spring clean): **proposed 2026-12-14, waiting for approval.** Part of [m3-jig.md](m3-jig.md) (Priority 2 — Medium). Depends on `2026-12-14-scenario-runner-and-library.md` and `2026-12-14-jig-plugin-shell.md`.
- 2026-12-15: slice 1: `tools/sim` (`combat`, `loot`), 4 unit tests. Analytic rather than N seeded runs: the formulas are pure, so an average is exact and instant.
- 2026-12-15: closed for now after slice 2, signed off by the user.
