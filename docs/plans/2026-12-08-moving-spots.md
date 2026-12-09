# Moving fishing spots (part 3 of `2026-12-08-skills.md`)

Status: **built 2026-12-09**, waiting for a playtest. Play accepted; scripting reworked after review (ADR 0014).

## Intent
A fishing spot now and then moves along the canal, so fishing asks for a little attention. It is also the first script
that runs by itself, with no player talking to anyone. What it adds, combat's special attacks will reuse.

## How it plays
- Every 1 to 3 minutes (each spot on its own clock) a spot goes to another of its places, watched or not.
- Whoever was fishing it stops and reads: "The fish have moved on." (draft). Clicking it again walks you there.
- Whoever was still walking to it follows, if it is still in view.
- Two spots never share a place. Each spot has about three, set in the area scene.

## Scripting: timers and events, not endless loops
- A script registers a handler for something that happens to a kind of NPC; here, its timer running out.
- A kind of NPC has named timers, each with its own range of beats, so different paces sit side by side. The world draws
  each wait and holds the time left; the handler runs, asks for what it wants, and **ends**.
- NPC AI and world events later use the same shape with more events (spawned, attacked, hurt, died).
- A short pause inside one run (`wait`) comes with the first content that needs it, such as a special attack.
- Why not one endless loop per NPC: what it remembers would live inside Luau, where the world cannot see, compare or
  keep it; a reload would lose it; and one error would stop that NPC for good.

## Rules this sets for later scripts
- A script asks and the world checks: it cannot name a tile that was not authored.
- No wall clock; the waits are drawn from the world's seeded generator, so a seed still reproduces a run. A `random` call comes with the first script that needs one.
- Anything an NPC must remember between runs is held by the world, not in a script's variables.
- A handler with no player cannot use the player calls (`say`, `options`, `exchange`, vars).
- The existing limits apply to each run. A failed run is logged and the timer is set again by default.
- Script time lands in the tick timing the runner already logs, so a world full of NPCs stays visible against the budget.
- Nothing is saved yet. A restart puts spots at home; a reload swaps the handlers and keeps the timers.
- Recorded as an ADR when built.

## Changes
- Maps: route stops under an `in_water` NPC mean its places. `content-check` wants water with a bank to fish from.
- Server: NPC timers in stage 2, in entity-id order; relocate; typings regenerated.
- Client: the spot vanishes and reappears, never slides. No protocol change expected; if one is needed, it is said first.

## Tests (written first)
- A timer fires on exactly its tick; the same seed gives the same moves and world digest.
- Fishers stop at the move and get one message; a walker follows; a spot never takes an occupied place.
- A player call, an endless loop and an error each cost one run, and the spot still moves later.
- A reload keeps the timers and runs the new handler.

## Not in this step
Spots running out, rarer catches, splash effects, scripts for objects or areas.

## Done when
You fish at the canal, the spot leaves, you follow it and carry on.
