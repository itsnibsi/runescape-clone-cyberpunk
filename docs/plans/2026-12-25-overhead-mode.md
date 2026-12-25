---
status: playtest
milestone: m4
depends: [2026-12-24-free-movement.md, 2026-12-24-active-combat.md]
updated: 2026-12-25
---
# Overhead mode: a trial of Diablo 4's camera and controls

Status: asked for by the user, 2026-12-25, ahead of the 15 plans that wait for play (they were told, and lifted the limit). Approved 2026-12-25 with the first of each choice. Steps 1 to 4 are built and wait for the user's play; step 5 follows their verdict.

## Goal
The user: "Maybe the wow-style movement was a mistake. What about something like diablo 2, 3 or 4 instead?" Build the Diablo 4 way as a setting beside
the present one (**Overhead** and **Behind you**), play the same fight and the same mining trip both ways, keep one and delete the other.
Only controls and camera are borrowed: no hordes, no loot showers. Skills, rules, content, server, protocol and saves stay as they are.

## How it plays
| | Behind you (now) | Overhead |
|---|---|---|
| Camera | low, comes round behind us | high and steady; never turns by itself |
| `W A S D` | ahead, back, turn | up, left, down, right on the screen, all at full running speed |
| Left mouse | click acts, drag orbits | click acts; near an enemy it attacks that one |
| Right mouse | click opens the menu, drag steers | opens the menu, no drag |
| Who is attacked | nearest to straight ahead | nearest to the cursor |
| Dodge | `V`, the way held | `Space` or `V`, the way held, else towards the cursor |

`C` parries, `F` uses what is near, `Tab` and `1` to `=` stay. There is no jump: it is only for show.

## Choices of feel (recommendation first; approving the plan takes the first of each)
1. **Which way we face:** the way we run, turning to the cursor to strike. *Or* always to the cursor: more of a shooter, spins while mining, more traffic.
2. **Turning the camera:** middle-drag turns it and it stays there. *Or* fixed for good, as Diablo has it: simpler, but some doors are never seen.
3. **Zoom:** wheel in tilts it lower, so the skyline and the tower can still be seen. First numbers: 16 m at 50°, in to 6 m at 25°. *Or* one tilt.
4. **Holding left on open ground:** does nothing. *Or* runs to the cursor, as Diablo 3 has it: easy to add later.

## Steps (one commit each, in order: they share files)
1. **Setting and camera.** Settings > Graphics, `Behind you` by default, changed while playing. `camera_rig.gd`, `mouse_look.gd`, `display_prefs.gd`,
   `options_panel.gd`. Tests: UI smoke for the setting; a new `overhead` part of the world smoke: running does not turn the camera, zoom changes the tilt.
2. **Running by the screen.** `steering.gd`: held keys go by the camera, the body turns the way it runs, the dodge as above. Tests: each of eight ways under two
   camera angles, full speed downwards, no `PutBack`; the present `steering` part still passes. **The user can try it from here.**
3. **Cursor and fighting.** `near_action.gd`, `world_view.gd`: the enemy nearest the cursor is marked before the click, and abilities take it; menus and tips as
   now. Tests: two enemies, the one by the cursor is struck; ore beside an enemy is mined when it is what is under the cursor; right click opens the menu.
4. **Seeing ourselves.** A walk through the market, a house, the City, the Cokeworks and floor 1 with pictures: fix what hides us in `step_aside` and
   `cut_walls`, and note what is too dear for a trial. Frame rate against `Behind you` in the same places. Docs: `design/interaction.md`, `playtest.md` with both trips.
5. **After the verdict.** Delete the loser with its settings and tests. If Overhead wins: an ADR that replaces the camera and keys of 0037, and `CLAUDE.md`.

## Risks
- **Tall buildings** hide us far more from above; they fade already, but were not judged in narrow City streets. Step 4 can grow: it is stopped at the five places.
- **More in view** may cost frames. Measured in step 4; zooming out is capped if it falls under 60 fps.
- **Clicks that mean two things:** what is right under the cursor always wins over an enemy near it.
- **Two modes to keep:** step 5 is part of the plan. No new feature is built for both.

## Out of scope (to `backlog.md`)
Aimed shots that can miss, holding to run, gamepad, phones (they keep tapping), new abilities, larger packs of creatures, remaking roofs.

## Checking
`studio godot scripts` while working, `studio check --changed` and the Godot smokes at each commit. No server or protocol change is expected: if one is needed, stop and ask.
The user plays one fight and one mining trip in each mode, about 20 minutes: which would you rather play for an hour?

## Log
- 2026-12-25: written from the client's camera, steering and targeting code. The server takes any facing and full speed in any direction, and turning on the spot
  does not end work, so the trial is client only. Not tried in the game yet.
- 2026-12-25: steps 1 to 3 built, client only as expected. A left or right press acts at once from overhead, since there is no drag to wait for.
- 2026-12-25: step 4, from pictures (`client/tours/overhead.txt`): the market, the City's streets, the Cokeworks, Footing and floor 1 read well, and what hides us
  fades. Nothing in `step_aside` or `cut_walls` had to change. We were a speck in a crowd, so the lens went from 65 to 48 degrees. No house was looked at: floor 1 stood in for
  indoors. Overhead is no dearer to draw: market 9.7 ms a frame against 11.5, City street 7.6 against 9.9, undercroft 11.5 against 13.4, Footing 6.5 against 6.6.
- 2026-12-25: the parry check of the world smoke failed once, with the machine busy, and passed the five times it was run again. Not explained.
