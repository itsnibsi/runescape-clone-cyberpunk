# Strategy: the foundation reset (2026-12-21)

Why this file exists: the project felt stuck. A full review (`CLAUDE.md`, `STATUS.md`, `vision.md`, `grind.md`, the
code, the checks) found the code healthy and the **direction and process** unhealthy. This records what was measured,
what was decided, what changed, and what is still unproven. Read it before reopening any of these decisions.

## 1. What is true (measured, not felt)

| Area | Finding | Evidence |
|---|---|---|
| Rust code | Healthy. fmt clean, clippy `-D warnings` clean, about 900 tests pass in 3 minutes | run on the committed tree |
| Godot client checks | **Were failing on the committed code**: net, persistence, world and ui smokes plus the map footprint check. Not game bugs; stale tests after the arrival intro and new art. Nothing ran them locally | `studio check` never ran Godot; fixed, see section 3 |
| Numeric safety | 156 cast warnings at about 140 sites across five lints, not the 67 the backlog counted. No item, money or XP exploit; five real defects (a divide by zero in `Rng::between`, a save's XP above the cap accepted on load, a migration that panicked on a malformed save, a negative-size allocation, a slot index that wrapped) | `docs/tech/cast-audit.md` |
| Server speed | Fine at slice scale (0.2 ms a tick for one player). Interest management was O(players x entities): 26 of 32 ms at 500 players | `docs/tech/performance.md` |
| Progression | Every skill ran out of new unlocks at level 15, then one method for 84 levels. Fabrication needed about 750 hours of salvaging to feed 79 hours of bench | `docs/design/grind.md`, `docs/design/progression-ladders.md` |
| World | Built at about half scale, almost no people, objects on open ground instead of spaces (the project's own review) | `docs/world/review-2026-12-16.md` |
| Process | About fifteen playtest items waiting at once; plans stuck in `playtest`; "iterate without running checks" rule; nothing pushed | `STATUS.md` before this commit |
| Tooling | About 6,300 lines of `tools/` plus a Jig editor plugin, against 553 lines of Luau content | line counts |

**The code is not the slump.** The slump is (a) the single scarce resource, the user's playtest time, being the gate for
everything; (b) infrastructure work that felt productive but did not move the thing the vision says is wrong (a small,
empty, dead-feeling world); (c) no definition of "finished game" so scope had no edge.

## 2. Decisions

Each is cheap to reverse. "Revisit if" says when.

**D1. Finish a game before building a platform.** The target is a **complete, single-player, 15 to 30 hour game**: the
market town, the landmark, four to eight skills with unlocks all the way up, one boss, a real arc. Open-ended depth
(skills past 99, the Exchange, crews, more regions) is what is added *after* that ships. Revisit if the user wants an
open-ended game first; the cost is a much longer road to anything finished.

**D2. The server boundary stays; the rest of the MMO tax stops.** Authority, ticks, seeded RNG, audited item moves
and a protocol are kept because they make rules testable and saves safe. The interest grid was already costing the
tick 26 of 32 ms at 500 players, so it was fixed (ADR 0030); that is the last multiplayer-driven change. Postgres-
readiness, rate limiting, account services and reconnect are removed from the active backlog until a second human is
about to play. Revisit if multiplayer becomes a dated goal.

**D3. Do not rewrite the server into the client process yet.** The backlog's 5.5 s "login" is unexplained. What was
seen on 2026-12-21 (debug server, a busy machine): the server takes about 1.4 s to load content before it listens, and
the client reports 2.8 s to "server started and connected". That is a hypothesis for a build-profile and content-load
cost, not proof the TCP hop matters. Measure a release server first (`docs/tech/performance.md`); if the child process
costs under a second there is nothing to win. Revisit if a release-mode start is still over 2 s.

**D4. `main` is always green, and the client is part of "green".** Added `studio check --godot` so the same checks CI
runs are one local command (section 3). The rule "iterate without running checks" is removed from `CLAUDE.md`.

**D5. The user's time is a budget, not a queue.** One playtest sheet (`docs/playtest.md`), ordered, about 30 minutes.
Items have a default; an item unanswered for 7 days is accepted by default and reversible. At most two plans are
active at once.

**D6. Tools earn their place.** No new tooling unless a named content or gameplay task is blocked without it. Existing
tooling is kept (it works and has tests) but not extended.

**D7. Propose and proceed on lore and names.** Placeholders are chosen, logged in `decision-log.md`, and renamed in one
pass when the user decides. Waiting on a name is the slowest possible way to find out it was fine.

**D8. Subagents are normal work, with limits.** Independent workstreams run in their own worktrees, at most three at
once on this 4-core machine, and the lead re-runs every check on the merged tree before believing a report.

## 3. What changed in this session

Branch `claude/foundation-reset`; every item is a commit, none is pushed (the Claude GitHub App is not installed on the
repository, so pushing from here is refused).

1. **Client checks repaired.** net, world and ui smokes and the map footprint check pass again; the three models that
   exceed their footprint have documented per-object allowances (`client/addons/map_export/model_check.gd`) instead of a
   looser global limit.
2. **`studio check --godot`.** Builds, then runs scripts, extension smoke, net, world, login, ui, workbench, gallery,
   Jig model test, exporter tests and maps; all 12 steps pass on the merged tree with Godot 4.8-stable. Headed runs now
   use the dummy audio driver, so screenshots work on a machine with no sound card.
3. **Numeric safety.** Five cast lints are enforced workspace-wide; five defects fixed with tests; `shared::numeric`
   holds the helpers (`docs/tech/cast-audit.md`).
4. **Working agreement.** New rules in `CLAUDE.md` (green main, tool freeze, WIP limit, default-accept playtests,
   propose-and-proceed, subagents), and `docs/playtest.md`.

5. **Server performance, measured.** `bench_tick` (`cargo run --release -p server --bin bench_tick`) drives the real
   content with seeded players and reports mean, p95, p99 and max per stage. Interest management was the cost (26 of
   32 ms at 500 players); a cell grid and a bordered pathfinding window cut the tick at 500 players from 32.5 to 11.0 ms,
   and 1000 from 124 to 39 ms, with byte-identical simulation and output (same `digest` and `out` hashes before and
   after). A loose regression guard runs in `cargo test`. See `docs/tech/performance.md` for method, ceiling (about
   1000 players in one 120x120 spot) and what was not measured (sockets, database, scripts under load).
6. **Progression ladders.** Every non-combat skill now gets something new at least every 10 levels to 99, and skills
   feed each other at measured ratios (`docs/design/progression-ladders.md`, `grind.md`). Hours to 99 with the best
   method open at each level, before to after: Salvaging 249 to 118, Fishing 290 to 118, Cooking 163 to 59,
   Fabrication 79 to 50. The feeder time per hour of the skill itself: Fabrication from Salvaging 9.4 to 2.65, Cooking
   from Fishing 3.8 to 1.7. About 51 new items, 43 recipes in all, 7 new seeded scenarios. **Not yet in the world:** 8 salvage and
   9 fishing sources exist as definitions but are not placed on any map, so in the live game Salvaging stops getting new
   sources at level 20 and Fishing at 15 until they are placed (steps in the ladders doc). Every name and number is a
   placeholder (`decision-log.md`), and the shorter road to 99 is a decision you may reverse.
7. **`client-ext` joined the cast lints**: about 33 sites fixed with checked helpers, out-of-range Godot values now
   clamp instead of wrapping.

## 4. Roadmap with kill criteria

A phase only starts when the previous one has passed its test. A failed test changes the approach *before* more is built.

| Phase | Goal | Pass test | If it fails |
|---|---|---|---|
| A. Green and fast (this session) | Checks green, numbers safe, performance known, progression has a spine | `studio check` and `studio check --godot` pass; `performance.md` has a measured ceiling | fix before anything else |
| B. One street corner | One corner of the market town at final standard: kit-built two-storey house, a stall, a dozen people, evening light | The user stands in it and says "that is our game" | change the art approach (kit, source, style); do not build more town |
| C. The town | Whole town blocked out grey, then dressed quarter by quarter; population and daily routines | Walking across is pleasant, it feels full, 60 fps at the budgets in `map_export --check` | cut scope of the town, not the standard |
| D. Deciding what to do tonight | Journal, ladders, pinned goals (mostly built) | The user plans an evening in under a minute | rework the journal, not the skills |
| E. Fights and dying | Auto/manual bar, one boss that demands attention, death numbers | Normal fights relax, the boss does not, a death stings | |
| F. The rest of the skills | Excavation, Bounty Hunting, Infiltration, Farming, one at a time | Each has something to do from level 1, something to look forward to, and feeds another skill | cut the skill |
| G. First hour and first quests | The tunnel, the billboard, the first job, the gun in the window | A stranger plays twenty minutes and wants more | |

Content budget per phase is tracked as counts in `STATUS.md` (items, recipes, quests, NPCs, places), so "how much game
exists" is a number, not a feeling.

## 5. What this session could not verify

- **Looks.** Godot renders here only through a software Vulkan driver too slow to produce a screenshot in the time
  limit, so nothing about how the game *looks* or *feels* was checked. That judgement is `docs/playtest.md`.
- **Client frame rate.** No GPU here. The client performance numbers in `plans/2026-12-15-client-performance.md` stand
  as the project last measured them.
- **Windows and macOS.** Only Linux ran.
- **Pushing.** Refused; see above.
