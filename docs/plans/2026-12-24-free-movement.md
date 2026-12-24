---
status: proposed
milestone: m4
depends: [2026-12-24-online.md]
updated: 2026-12-24
---
# Free movement, a modern camera and fighting on the move

Status: waits for the user's choice of scheme. Playable sketch: `free-movement-lab/index.html` (open it in a browser). Nothing here is built.

## Goal
The user (2026-12-24): "I don't like the gameplay." Free movement with WASD, a mouse camera like World of Warcraft, E to interact, more modern and
fun. This replaces click-to-walk as the main way to play. It changes pillar 5 and the opening of `CLAUDE.md`, and `design/interaction.md`; an ADR goes with step 2.

## Schemes (recommendation first)
| | Hybrid | Classic | Action |
|---|---|---|---|
| Like | Guild Wars 2, modern WoW | WoW as it was | TERA, Black Desert |
| A, D | strafe, by the camera | turn; strafe with right mouse held | strafe |
| Q, E | dodge, interact | strafe, strafe (interact is F) | dodge, interact |
| Mouse | free cursor; right-drag looks | left orbits, right steers | always looks; a key frees it |
| Fighting | Tab or soft target, dodge, marked blows | Tab target, no dodge | crosshair, every swing pressed |
| 100 ms tick | fits | fits best | poor without rewinding time on the server |

E cannot be both strafe and interact, so asking for both WASDQE movement and E to interact means choosing. Hybrid gives E to interact and Q to dodge.

## What stays
The server decides everything. The tile grid stays for walls, water, content, creatures' paths, scripts and the map editor. Beats, abilities, skills, items,
quests and the world stay. A player's position becomes fixed-point, and `tile()` is worked out from it for everything that asks.

## Steps (one commit or more each; each can be played)
1. **Camera.** Right-drag looks, a click without a drag still opens the menu, zoom from 2 m, walls push the camera in, field of view and speed in Settings. Client only;
   click-to-walk still works. Needs shapes for the camera to hit: today walls are only cut away.
2. **Movement.** *Risky: protocol and saves.* `Move { seq, direction, yaw }` on change, the server's answer with the last `seq`, one integrator in `shared`
   run by both sides, sliding along walls, a speed budget against cheating. Tests first: same path on both sides, 0 to 250 ms of delay with loss, corners, stages' own walls,
   trams and teleports. Jump is only for show: the map has no obstacle heights.
3. **E to interact.** Nearest thing in front, marked and named; sends today's `InteractNpc`, `InteractObject` and pick-up. Reach becomes a distance with no wall between.
4. **Fighting.** `SetTarget`, Tab and soft targets, swings while moving, dodge with charges, more creatures with `WindUp` (the floor sweeper has it).
5. **Creatures and feel.** Closing in without flicker at tile edges, turning, landing, footsteps. Then a walk of the whole world for snags.

## Decisions for the user
- **Scheme:** Hybrid (recommended), Classic or Action.
- **Click-to-walk:** (a) keep it as an option, also for phones; (b) remove it once step 3 stands. Recommended: (a) until step 3, then judge.
- **Run energy:** (a) drop it, and spend a small stamina on dodges only; (b) keep it. Recommended: (a). Running out of breath is worse when you steer yourself.
- **Dodge:** (a) avoids marked blows only; (b) avoids everything for a moment. Recommended: (a), which the server can judge fairly with delay.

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
