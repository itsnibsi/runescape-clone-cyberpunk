---
status: playtest
milestone: m4
depends: [2026-12-24-free-movement.md]
updated: 2026-12-24
---
# Active combat: read the blow, answer it, punish it

Status: asked for and approved ahead by the user, 2026-12-24 ("make action and combat more reactive and active. Then finish it"). It takes over
step 4 of `2026-12-24-free-movement.md`. The choices below are Claude's, logged in `decision-log.md`, and easy to reverse.

## Goal
Today a fight runs itself: pick a target, stand near it, and dice decide. Only the floor sweeper asks anything of you. After this, every creature
shows what it is about to do, you have three answers, and a good answer opens it up for a few seconds. Someone who only stands and swings still
wins at their own level, but slower and with more food eaten.

## The loop
**Tell → answer → opening → payoff.** Numbers are first drafts, in scripts and TOML wherever they are rules.

| Tell | Looks like | Step or dodge off | Parry (`C`) | Shove or another stun |
|---|---|---|---|---|
| Aimed blow | one orange tile, 2 beats | yes | yes | calls it off |
| Wide blow | red square, 3 tiles across or more, 3 beats | yes, usually needs the dodge | no | calls it off |
| Plain swing | none | no | takes the damage, no opening | - |

- **Parry:** half a second (5 ticks), then a 3 second wait. A parry that turns an aimed blow gives the wait back at once.
- **Opening:** the creature reels for 4 beats: it does not act, blows on it always land and do half as much again. Won by parrying an aimed blow, by
  a dodge in the last 0.8 seconds of a tell, or by a stun that breaks a tell. Each also gives 15 adrenaline. Walking off early is safe but wins nothing.
- **Pressing beats waiting:** the shared wait after a swing falls from 3 beats to 2; an ability you press builds 10 adrenaline, one used automatically 5.
- **No target needed:** an attack pressed with none takes the nearest enemy in front, as `Tab` would.
- **Two new abilities:** *Shove* (Defence 1, light, stuns 1 beat, the answer to a tell) and *Sweep* (Strength 5, hits everything beside you).

## Steps (one commit each)
1. **Engine.** *Risky: protocol 43, one review.* Parry intent, wide marks, openings, late dodges, pressed against automatic. Tests first: each row of the table,
   the edges of each window, a parry on cooldown, two attackers, replays give the same digest. Docs: `protocol.md`, `combat.md`, `scripting.md`.
2. **Creatures.** One shared script for tells; dog lunges, rats bite, scavenger swings overhead then wide, the shunter slams and gets worse at half
   health, the sweeper keeps its blow. Tests: every creature that can be fought has a tell, and each lands on who stays. Docs: `combat.md`.
3. **Abilities.** Shove and Sweep, with icons. Tests: Shove breaks a tell, Sweep hits each neighbour once and never a guard.
4. **What you see.** Wide and aimed marks in their own colour and shape, a flash when the parry would work, a parry pose, a reel, a word over the head, a brief
   hold on heavy hits, a small camera kick (a setting), sounds. `C` in the key list, its wait beside the dodges. Check: Godot smokes, pictures.
5. **Balance.** The play bot fights three ways: stands, dodges, parries. Target: at even level standing wins with food, answering takes a third less
   time and half the damage. Docs: `grind.md`, `playtest.md`.

## Risks
- **Delay.** Half a second is judged on the server when the key arrives. Tested with 100 and 200 ms added; if parries feel late, widen the window.
- **Harder for beginners.** Tells do more damage than a plain swing, so a creature's share of plain swings goes down with it. Step 5 measures this.
- **Running in circles** dodges every tell: it is safe but wins no opening, and plain swings still land.
- **Colour alone** must not carry the difference: aimed is a filling tile, wide a hatched square with a border.

## Out of scope (to `backlog.md`)
Creatures that shoot, the combat triangle, fights between players, combos, aimed weapons, a boss for five (online stage 4).

## Checking
Tests per step, full `studio check` and the Godot smokes at the end, a filmed fight, then the user: does winning feel like your doing?

## Log
- 2026-12-24: written after reading `world::{combat,abilities,runs,steering}` and the fight scripts.
- 2026-12-24: steps 1 to 3 built. Rats and dogs show every third attack, not fourth: they fall in a few swings, and the shutter balance test holds with it.
- 2026-12-24: steps 4 and 5 built. Answering takes 20 to 32% less time and 62 to 83% less damage than standing (`answer_balance_tests.rs`), so nothing was tuned.
  The 200 ms delay was tested in the simulation, not over a real line. Filmed: `studio godot play-bot answers`. Waits for the user's play.
