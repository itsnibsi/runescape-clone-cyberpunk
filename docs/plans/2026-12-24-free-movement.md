---
status: playtest
milestone: m4
depends: [2026-12-24-online.md]
updated: 2026-12-24
---
# Free movement, a modern camera and fighting on the move

Status: the user chose **Classic** and **free running** (2026-12-24). Steps 1 to 3 are built and wait for play; step 4 is part built. Sketch: `free-movement-lab/index.html`.

## Goal
The user (2026-12-24): "I don't like the gameplay." Free movement with WASD, a mouse camera like World of Warcraft, E to interact, more modern and
fun. This replaces click-to-walk as the main way to play. It changes pillar 5 and the opening of `CLAUDE.md`, and `design/interaction.md`; an ADR goes with step 2.

## Schemes (Classic was chosen)
| | Hybrid | Classic | Action |
|---|---|---|---|
| Like | Guild Wars 2, modern WoW | WoW as it was | TERA, Black Desert |
| A, D | strafe, by the camera | turn; strafe with right mouse held | strafe |
| Q, E | dodge, interact | strafe, strafe (interact is F) | dodge, interact |
| Mouse | free cursor; right-drag looks | left orbits, right steers | always looks; a key frees it |
| Fighting | Tab or soft target, dodge, marked blows | Tab target, no dodge | crosshair, every swing pressed |
| 100 ms tick | fits | fits best | poor without rewinding time on the server |

E cannot be both strafe and interact: in Classic, F interacts.

## What stays
The server decides everything. The tile grid stays for walls, water, content, creatures' paths, scripts and the map editor. Beats, abilities, skills, items,
quests and the world stay. A player's position becomes fixed-point, and `tile()` is worked out from it for everything that asks.

## Steps (one commit or more each; each can be played)
1. **Camera.** Right-drag looks, a click without a drag still opens the menu, zoom from 2 m, walls push the camera in, field of view and speed in Settings. Client only;
   click-to-walk still works. Needs shapes for the camera to hit: today walls are only cut away.
2. **Movement.** *Risky: protocol and saves.* Built as ADR 0037 has it: the client moves and the server checks, instead of both running the keys.
   Jump is only for show: the map has no obstacle heights.
3. **F to interact.** Nearest thing in front, marked and named; sends today's `InteractNpc`, `InteractObject` and pick-up. Reach becomes a distance with no wall between.
4. **Fighting.** Built: Tab, swings while moving, dodge with charges. Creatures keep up with a runner. Left: more creatures with `WindUp` (the floor sweeper has it).
5. **Creatures and feel.** Closing in without flicker at tile edges, turning, landing, footsteps. Then a walk of the whole world for snags.

## Decisions
- **Scheme:** Classic, by the user. The dodge has a key of its own, `V`: they asked for dodge charges, and `Q` steps aside.
- **Click-to-walk:** a setting, off; always on for phones. Clicking a thing still walks up to it.
- **Run energy:** gone, by the user. Two dodges, each back after 4 seconds.
- **Dodge:** carries you out of a marked blow; it gives no moment of safety.

## Risks
- **It feels like rubber.** Step 2 is not merged until it feels right with delay added on purpose.
- **Reach at tile edges** may flicker while standing astride two tiles: reach is measured by distance from step 3.
- **Bandwidth in crowds:** positions are sent by change; the 1000-player load test is run again.
- **Tests:** tick-exact walking tests, protocol bytes, load-test hashes and the world smokes. `WalkTo` stays beside the new messages, so most should hold.
- **The world was built to be seen from above.** Roofs, fronts and far views may need work once the camera is low.

## Out of scope (to `backlog.md`)
Swimming, climbing, mounts, gamepad, jumping that matters, player collision, aimed weapons.

## Checking
Tests per step, full `studio check`, Godot smokes, load test after step 2, and ten minutes of play from the user after steps 1, 2 and 4.

## Log
- 2026-12-24: written from a code audit and a study of seven MMORPGs; sources are linked on the sketch page. TERA's wiki refused the fetch, so TERA rests on PC Gamer and ludo.guide.
- 2026-12-24: the user tried the sketch ("Doesn't feel good", of the real game too), chose Classic and free running. Built: steering, camera, keys, `F`,
  `Tab`, dodge; run energy removed. Checked with tests, smokes and a filmed run; not yet with delay added on purpose, nor by the user.
- 2026-12-24: step 4 was finished by `2026-12-24-active-combat.md`. Step 5: footsteps by what is underfoot, and a landing that is heard. Left: the walk of the world.
- 2026-12-24: step 5, closing in: someone who swayed a hand's width over the edge of a tile made a creature take 49 steps in 10 seconds. Corners count for creatures too now, once their target steers; it takes two at most (`steering_tests.rs`).
- 2026-12-24: an order given while turning on the spot was dropped without a word if the turn reached the server after the walk began
  (likelier on a slow line). A `Steer` from where someone was walked off is now heard as only a turn.
- 2026-12-24: step 5, the walk of the world: `server/tests/walk.rs` pushes a body from every distinct spot people can reach (331 000 tiles, all levels),
  five ways off each open direction, and nothing catches. It reads collision only: a model that looks solid and is not, or the other way, needs eyes.
