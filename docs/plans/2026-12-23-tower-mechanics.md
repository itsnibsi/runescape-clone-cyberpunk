---
status: playtest
milestone: m3
depends: [2026-12-22-tower-engine.md]
updated: 2026-12-23
---

# The Dead Tower's three missing mechanics

Status: built 2026-12-23, waits for the user to play it. Design: `docs/world/tower/pitch.md` ("Smallest playable slice", 4, 5 and 7).

## Goal
Salvaging becomes a choice, the choice has a price, and the sweeper can be answered by moving. Until these stand the slice
cannot be judged: today it is click-and-wait beside creatures that ignore you.

## Steps
1. **Two ways to work a thing.** A thing's gathering data may list ways, each its own menu option with its own chance, amount,
   XP, turn length and noise. The wire shutter gets *Pry* (as Salvage is today) and *Rip* (2 wire a success). Everything with
   one way stays as it is. Client: both show in the right-click menu; the left click is Pry. Tests: each way pays what it says,
   gathering golden tests unchanged, conservation. Docs: `design/skills.md`, `design/content.md`, `guides/`.
2. **Noise.** A script verb that sets creatures within some tiles on the run's owner, if they are of the kind that attacks, are
   free, can walk there and are inside their leash. A safe zone stops it. Rip calls it on every success, 8 tiles. Tests:
   distance, walls, leash, safe zone, busy creatures, determinism. Docs: `design/scripting.md`, `design/combat.md`.
3. **A wind-up you can see.** A creature may have a heavy blow: every few swings it stops, shows a warning for some beats,
   then strikes the tile you stood on. If you have left its reach the blow misses. Written in the sweeper's own `attack` script with
   `wait_ticks`; the engine adds the warning (**protocol**: tests first, a review of the diff) and a reach check. Client: a
   raised pose and a mark on the ground. Tests: stay and be hit, step off and be missed, stun ends it.
   Docs: `design/combat.md`, `design/protocol.md`.
4. **Tune by play.** Numbers from the pitch, checked with `studio` scenarios: ten minutes of each way through the arcade, so that
   neither Pry nor Rip is always right.

Steps 1 and 2 go in order. Step 3 shares no files with them but the verb list.

## Starting numbers (the user's to change)
Rip: 2 wire a success, 15 XP each, same turn length, noise 8 tiles. Sweeper: every third swing is heavy, 3 beats of warning,
twice the damage.

## Risks
- Rip is simply always right, because rats are also XP and rags. Step 4 looks for this; the first lever is fewer items before it
  runs dry when ripped.
- Dodging on touch and at 0.45 s a tile may be too tight: the warning's length is data.

## Out of scope
Ranged drones, stealth, noise from fighting, upper floors, models.

## Checking
`studio check`, scenarios and Godot smokes per step; the user plays the arcade and one sweeper.

## Log
- 2026-12-23: all four steps built. The starting numbers stood: in ten simulated minutes a new character gets more wire by Pry, a
  fighter of level 15 more by Rip, and Rip always costs more health. A heavy blow lands on the marked tile, not on whoever is still in reach.
