# Bloombench 5b: Simulation Lab — Combat, Loot, and Progression Labs

Status: **proposed 2026-12-14, waiting for approval.** Part of [m3-bloombench.md](m3-bloombench.md) (Priority 2 — Medium). Depends on `2026-12-14-scenario-runner-and-library.md` and `2026-12-14-bloombench-plugin-shell.md`.
Goal: build quantitative balance and progression analysis tools on top of the real server simulation (`TestWorld` / Scenario Runner) so combat, drops, and skill loops can be tuned with data.

## Scope
- **Combat Lab (`studio sim combat` + Bloombench `Sim` tab):**
  - Configure character skills, gear, implants, ability bar, target NPC, and encounter rules.
  - Run N seeded encounters through the real server combat/tick loop and report DPS, damage per ability, time-to-defeat, incoming damage, adrenaline generation, cooldown utilization, deaths, and NPC aggro/leash triggers.
- **Loot Lab (`studio sim loot` + Bloombench `Sim` tab):**
  - Select an NPC drop table and simulate thousands of seeded kills via the real drop resolver.
  - Output observed item frequencies, rare drop rates, expected Scrip/value per kill, variance/extremes, and comparison against declared drop weights.
- **Progression Lab (`studio sim progression` + Bloombench `Sim` tab):**
  - Analyze XP rates, gather success curves, burn rates, and recipe material chains across skill levels 1–99 (`shared::xp`).
  - Answer: actions/time to target level, material bottlenecks across linked skills, and grind estimates for quest skill checks (economy analysis deferred until the Exchange milestone).

## Explicitly out of scope
- Exchange/market economy simulation (deferred to the Exchange milestone) or client-side combat formulas duplicating Rust rules.

## Tests and checking
- Deterministic tests for Combat Lab, Loot Lab, and Progression Lab confirming identical seeds yield identical reports and Loot Lab frequencies converge within expected statistical bounds on known tables.
- Snapshot tests on `--json` simulation report outputs.
