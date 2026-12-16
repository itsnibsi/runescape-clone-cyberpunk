---
paths:
  - "server/**"
  - "shared/**"
---
# Server and shared logic

Read the system's `docs/design/` file and `docs/tech/system-map.md` first.

- Game logic gets tests (XP, combat math, cooldowns, drop rolls, pathfinding, script APIs), with a seeded RNG and
  tick-stepped simulation (`server::harness::TestWorld`); run them at commit, not after each edit. Inventory and bank
  operations and persistence are risky: failing tests before the implementation.
- Deterministic: the same input and seed give the same world. All rolls come from the world's RNG.
- Gameplay durations are whole ticks (100 ms), never wall-clock time; content states them in beats (6 ticks).
- A tick runs in a fixed order, documented in `docs/tech/tick-order.md`. Update it when a stage changes.
- Validate every intent. Never trust client positions, timings, item counts or damage.
- Players are sent only what is in their view range.
- Tick work stays far under 100 ms (aim under 50 ms). Measure, don't guess.
