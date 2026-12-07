# Fast server ticks

Status: built 2026-12-07.

## Goal
Input is acted on within about 100 ms, while walking, running, actions and energy keep today's speeds.

## Why
The throwaway experiment (branch `spike/fast-tick`) measured click-to-movement from standstill at 79 ms on average
(116 worst), against 295 ms (625 worst) on the 600 ms beat. Nico played both and prefers the faster one.

## Approaches
- **Keep the 600 ms tick, add instant cosmetic feedback.** Cheapest, but nothing actually happens sooner.
- **100 ms ticks, personal timers.** Each character's step or action starts when asked and then takes its normal time.
  **Chosen.** Gives up the shared rhythm in which everyone acts in unison.
- **Event-driven server without a fixed tick.** Lowest delay, but loses determinism and replayable tests.

## Design
- A **tick** is 100 ms (`TICK_MS`). A **beat** is 6 ticks, 600 ms (`TICKS_PER_BEAT`), the unit of game pacing.
  Code counts ticks. Content data (attack speeds, gathering times, cooldowns) is written in beats and converted on
  load, so the numbers stay familiar.
- Walking is one tile per beat, running one tile per half beat. A character mid-step finishes it before turning or
  changing speed. Clicking repeatedly never makes anyone faster.
- An action fires once its target is in reach and the last step is finished.
- Run energy: 33 or 34 per running tile (alternating, so 67 per beat), 45 back per beat otherwise.
- Autosave stays once a minute. The hard tick budget becomes 100 ms; the soft one stays 50 ms.
- The client glides a walked tile over 600 ms and a run tile over 300 ms.
- No classic mode, `F6` or `SetSnappy`. Protocol version 6, because tick numbers change meaning.

## Not in scope
How combat input should feel (queueing an ability, eating and switching weapon together) is decided in the combat plan.
The 3-beat global cooldown stays as written.

## Work
Built fresh on `main`, tests first. The experiment branch is deleted afterwards.

1. `shared`: the two constants and run energy per tile.
2. `server`: per-character step timer in movement, actions wait for it, energy, autosave, tick budget, interval.
   Existing tests are rewritten in beats.
3. `client-ext`: glide time by speed.
4. Docs: ADR 0010; `tick-order`, `protocol`, `pathfinding`, `interaction`; `CLAUDE.md` §2 (tick loop, "time is measured
   in ticks") and §5.3 ("600 ms tick base").
5. Verify: tests, lint, smoke tests, click delay again, and tick cost with `path_bench` and server timing logs.

## Risks
- Six times as many ticks. A worst-case path search takes about 0.8 ms in release, well inside the budget at this
  scale; interest management is O(players squared) per tick and will need its chunk grid sooner (backlog).
- The 8 messages per tick cap now allows six times the rate. Lower it to 4.

## Outcome
- Click to movement from standstill: 68 ms average, 110 ms worst (20 clicks).
- Tick work, debug build, one player: 44 us median, 767 us worst over 273 ticks, no overruns. Worst-case path search
  in release: about 1 ms median, 2 ms worst.
- Beyond the plan: the per-connection outbound queue went from 64 to 256, so a stalled client is not dropped sooner now
  that messages come more often. `pathfinding::advance` is gone. A lone running tile now costs energy.
