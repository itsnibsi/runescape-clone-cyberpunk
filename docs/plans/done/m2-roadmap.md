# Milestone 2: East along the Line to Pleasant Acres

**Milestone 2 is complete (2026-12-14).** Direction approved 2026-12-11; the handcar quest was dropped (stations are found on foot instead).
Background: `docs/world/world-plan.md`, `travel.md`.

## Already built
Six squares east (dead highway, cokeworks, outer streets, Pleasant Acres), the level crossing quest, stairs and
ladders between levels, the buried rail yard, and squares built ahead of the player (ADR 0017).

## Definition of done
- [x] **The journey does not hitch.** Junction to Pleasant Acres at a run with no frame over 16.7 ms in play.
      _The 60 ms hill step is fixed (headless worst now 16 ms). Judged from an F5 run, 2026-12-14._
- [x] **The Line trams** (built 2026-12-13, judged in play 2026-12-13; `done/2026-12-13-line-trams.md`). Stations with a
      departures board and a platform (the junction, the cokeworks, Pleasant Acres), a called tram that pulls in, carries
      you at three times running speed and lets you out; free, open to all, passing trams and people on the platforms.
      More stations wherever a place is worth one. **Stops are found on foot** (built 2026-12-13, protocol 33,
      `done/2026-12-13-station-discovery.md`): the board is a map; unfound stops are hollow and cannot be ridden to.
- [x] **Honest landmarks.** The City and the Mountain stand at their true places, grow as you near them, and replace
      the placeholder skyline.
      _Built 2026-12-11; judged in play 2026-12-13._
- [x] **A reason to go.** Quests or work out east that the junction cannot give.
      _Built 2026-12-13 (`2026-12-13-acres-quests.md`): the level crossing, the cokeworks job board (Foreman Odum;
      pipe lengths need Fabrication 12), "The model home" (Gus, the Hostess); judged in play 2026-12-13._
- [x] **A second town.** Pleasant Acres holds up as a place: a bank or a way to bank, a shop, a clinic to wake at.
      _Built 2026-12-13 (Walt's credit union hatch, Dell's commissary, Nurse Pruitt; nearest-clinic respawn); judged in play 2026-12-13._
- [x] **Interface v1** (approved earlier; UI v1 marked finished 2026-12-14): target box, hits by kind, low-life warning, effect
      strip, level-up banner naming the unlock, next unlock on a skill, quest-started banner, locked dialogue options.
      _Built 2026-12-13/14; UI v1 plans moved to `done/`. Evolution into composable widgets and Theme Type Variations moves to Milestone 3 (UI Atlas v2)._

## Order
1. Landmarks (client only; positions are settled in `travel.md`).
2. Interface items that need no server change, then those that do (hits by kind, locked options).
3. Line trams (a new way of moving: protocol change, so planned and reviewed).
4. Quest proposals, then the quests.

## Not in this milestone
The Exchange, multiplayer, crews, other regions. Park ideas in `docs/backlog.md`.
