---
status: playtest
milestone: m4
depends: [2026-12-24-active-combat.md]
updated: 2026-12-25
---
# Click to walk again: RuneScape 3's controls, brought up to date

Status: asked for by the user, 2026-12-25, after trying to replace them twice. Approved 2026-12-25 with the first of each choice. Steps 1 to 3 are built and wait for play; step 4 deletes the others after it. It takes the place of `2026-12-24-free-movement.md` and
`2026-12-25-overhead-mode.md`: both are closed by step 4.

## Goal
The user: "Let's go back to the modernized RuneScape 3 control set instead." That is what the game had until 2026-12-24 (click to walk, camera on `W A S D`, abilities on
`1` to `=`), with what was gained since: active combat, dodge and parry. One set of controls; "Behind you" and "Overhead" are deleted.

## The controls
| Input | Does |
|---|---|
| Left click | walks there, or does the first thing on what is under it |
| Left held on the ground | keeps walking towards the pointer (new) |
| Right click | the menu |
| `W A S D`, arrows, middle-drag, wheel | turn, tilt and zoom the camera, 5 to 32 m, 14 m at 42 degrees to begin with; it never turns by itself |
| `1` to `=` | abilities; with nobody picked out, the enemy nearest the pointer |
| `Space`, `C` | dodge towards the pointer, parry |
| `F`, `Tab`, `R` | use what is nearest, next enemy, run or walk |

## Choices of feel (recommendation first; approving takes the first of each)
1. **Clicking the ground in a fight:** you step there and go on fighting once in reach. *Or* it ends the fight, as before 2026-12-24: every step out of a marked blow then costs a click to go back in.
2. **Running** stays free. *Or* run energy comes back with the old controls.

## Steps (one commit each, in order)
1. **Camera and mouse.** The old camera's keys, distances and drag, keeping today's care for walls, ground and the lens. A click walks, holding goes on walking (a new order at most
   every 0.2 s). Clicking is no longer a setting. Tests: world smoke for walking, holding, letting go, and each camera key; phones still tap.
2. **Fighting by click.** *Touches server rules: tests first, one review.* A walk ordered in a fight keeps the opponent (choice 1). Dodge and abilities by the pointer, kept from
   Overhead. Tests: step out of a wide mark by click and strike again unasked; walking out of the leash ends it; talking or mining ends it; replays give the same digest.
3. **Balance.** The play bot answers blows by clicking away and by dodging; `answer_balance_tests.rs` must hold its numbers.
4. **Take the others out.** Steering by keys, turning, side steps, jump, autorun, the right-button drag, both settings and their tests. The server's steering stays, for the dodge.
   ADR 0040 replaces most of 0037; `CLAUDE.md` (opening, pillar 5), `design/interaction.md`, `playtest.md`, `STATUS.md`; `git rm` both older plans and `free-movement-lab`.

## Risks
- **You disliked click-to-walk** on 2026-12-24 ("I don't like the gameplay"). Holding, the dodge and fights that need answers are the difference; play after step 2, before step 4 deletes anything.
- **Marked blows need quick feet:** a click walks tile by tile, slower to start than a key. The half-second parry and the dodge do not depend on it. Step 3 measures it.
- **Saved keys:** `W A S D` change meaning, so old choices for the removed actions are dropped and the camera's start from their defaults.

## Out of scope (to `backlog.md`)
More ability bars, one-tap menus, a free camera, gamepad.

## Checking
`studio check` and the Godot smokes at each commit; full `studio check` after step 2. The user plays a scrap run and a dog fight after step 2, 15 minutes.

## Log
- 2026-12-25: written from the code before `7e34ba8c`, today's code and the RuneScape wiki. No RuneScape 3 update with walking on `W A S D` was found: there those keys move the camera.
- 2026-12-25: steps 1 and 2 built. The three sets stand side by side in Settings > Graphics > Controls until step 4. A step away first held its ground for good; the boss for five could not
  be beaten that way, since it does not follow, and it cost the extra click choice 1 was to spare. So a step out of a blow goes back in once it has landed; any other stays.
- 2026-12-25: step 3: the balance tests and the boss hold with no number changed. The play bot stepped off a sweeper's and a shunter's blow by clicking, and parried one.
- 2026-12-25: seen once each in the world smoke and not again: the shooting part's dog missing from the target box (then 6 of 6), and `F` on a Mechanic unanswered (then 4 of 4, after
  the new check stopped sending two commands at once, which is the likely cause).
