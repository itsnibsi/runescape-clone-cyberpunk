# The first area (M1 step 7d)

Status: **draft, awaiting approval**.

The place itself (premise, layout, landmarks, people) is in `docs/world/junction.md`.

## Intent
Replace the test yard with the town the slice is played in. It should feel **alive**: people who move and talk, and a
place that is not still.

## Goals
- The town in `docs/world/junction.md`, walkable end to end, with its trouble readable from what you see and overhear.
- People who walk about and say things unprompted, to nobody and to each other.
- 60 fps at 1920x1080 on a GTX 1070 (debug build, as measured in 7c).

## Not in this step
Dialogue, the quest, shop, bank, skilling, fighting (steps 10 to 15): only room for them. Doors, roofs, interiors, upper
floors, terrain height. Sound, day cycle, daily routines, a train. Action animations such as carrying. Minimap (7e).

## Approaches
- **A. Walk it first, then fill it (chosen):** the layout is judged while it is cheap to change; it looks bare for a while.
- B. Life systems in the test yard first: easier to test, but the town arrives late.
- C. One corner to finished quality, then grow: early taste of the feel, but moving things means redoing polish.

## Decided with the user
- The premise: late train as the spine, scrip paid against the cargo, signal box as landmark.
- "Alive" means moving people, overhead talk, smoke and flicker.
- Approach A.

## Builder's calls (correct any of these)
- **Size:** about 96 x 64 tiles (under a minute to walk across), spanning two map squares, framed by forest and canal.
- **Buildings** are open-fronted stalls and sheds. The signal box is solid, so the watcher stands at its foot.
- **The test yard goes.** Its pieces are reused; the town is the only area. The layout is placed with the palette's node
  types, so you can rearrange it in the editor.
- **Old characters** keep their saved position if it is still walkable, else start at the new spawn.
- **Mara stays put** near the player start, which also keeps the smoke tests' walk (3 east, 3 north) meaningful.

## Stages
Each ends with something you can look at.

**1. Rough town.** Ground, water, walls, existing pieces and stand-ins for the platform, rails and signal box. People
stand at their places. **You walk it and judge distances and layout** before anything else.

**2. Frame rate.** Draw repeated models in batches and switch off distant lamp lights. Measured before and after.

**3. People.**
- *Movement,* server-side and from the seeded world RNG: stand, wander within a radius, or follow a route drawn in the
  area scene, with pauses. NPCs never leave walkable ground and never block players.
- *Interaction with a mover:* walking to talk follows the NPC, and the NPC stops and faces you once addressed.
- *Talk:* overhead lines kept in content data, chosen by the server so everyone nearby sees the same. Lone remarks at
  irregular gaps, and short two-person exchanges when both are close. Not often enough to nag.
- Overhead text is a new message, so the protocol version goes up.

**4. Dressing.** Rails, platform, tarped cargo, signal box, stalls, awnings, scales, workbench, cookfire. Smoke and lamp
flicker. A few more people models from the Quaternius packs already in use, recoloured. CC0 or our own, all logged.

## Tests
Server and shared logic test-first with a seeded RNG and stepped ticks: movement stays in bounds, routes loop, the same
seed gives the same town, following a moving target, line timing. Existing smoke and map checks updated for the town.
Looks are judged by screenshot and by you.

## Done when
You press F5, see the cargo and the empty track, hear (read) someone worry about it, walk the whole town, and think it
looks like people live there.

## Left to the builder
Exact layout, movement and talk timings, pieces and models, file formats. Spoken lines and examine texts are drafts in
the approved voice, for you to edit.
