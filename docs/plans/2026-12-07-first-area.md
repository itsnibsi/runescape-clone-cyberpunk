# The first area (M1 step 7d)

Status: **approved 2026-12-07**.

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

---

# Implementation plan
Executed inline on `main`. Stage 1 in detail; stages 2 to 4 are detailed after the layout verdict.

## Global constraints
- Player start stays at tile (32, 32) and Mara at (30, 34): server, client and smoke tests rely on the start.
- Tiles 3 east and then 3 north of the start stay clear, with nothing named just south of them or of Mara.
- Town is 96 x 64 tiles, `x` 0 to 95 and `y` 0 to 63 (north is high `y`): squares 0_0 and 1_0.

## Review focus
1. An NPC or heap walled off by the layout: every one must be reachable from the start.
2. A character saved in the old yard on a tile that now blocks: starts at the spawn (existing test).
3. Walking off the edge of the town or into the canal: you stop at the nearest walkable tile.
4. Talking to someone other than Mara: no counting line.
5. Frame time before batching: measured and reported, not assumed.

## Stage 1: the rough town
1. **Failing test** in `server/src/world/scene.rs`, replacing the test-yard one: shipped content has Mara at (30, 34),
   Ostrik, Bel, the watcher, the medic, the fisher and two haulers; three slag heaps; and a path from the start to a
   tile in reach of every NPC and heap. Run `cargo test -p server scene` and see it fail.
2. **Failing test** in `server/src/world/interaction.rs`: talking to a non-Mara NPC answers
   "`<name>` has nothing to say yet." Then make `reply` do that, keeping Mara's line.
3. **Content:** NPC definitions; stand-in objects `rail`, `cargo_stack`, `signal_box`, `scales`, `workbench`, `cookfire`
   with box models in `client/models/`; `cargo run -p content-check -- --write`.
4. **Area:** `client/areas/junction.tscn` replaces `test_yard.tscn`; export the maps.
5. **Checks:** update `world_smoke.gd` for two loaded squares; `cargo test --workspace`, fmt, clippy, `content-check`,
   exporter tests and `--check`, all four Godot smoke tests.
6. **Screenshots and frame time**, docs, commit. **Stop for the layout verdict.**

## Stages 2 to 4
As under *Stages* above.

## Outcome of stage 1 (awaiting the layout verdict)
- Town built; its first draft was placed by a one-off script from hand-chosen coordinates (forest and weeds scattered),
  and the scene is edited by hand from now on.
- Frame time at 1920x1080 (debug build, from the start): 9.3 ms, and 9.1 ms with the camera pulled far out.
- The smoke test no longer assumes Mara is the only person in view.
- Reviewed by the author only.

## Layout verdict and stage 2
- Layout accepted. Added on request: a level crossing on the way to a bigger, taller, lit signal tower.
- Frame time at 1920x1080 at eight spots, nothing else running: 7.5 to 9.8 ms. **Batching and light culling are
  postponed** (backlog); revisit when the town is dressed.

## Stage 3 plan: people
- **Data.** A map NPC spawn takes `wander = <radius>` or `route = [[x, y], ...]` (waypoint child nodes in the scene).
  `NpcDef` takes `says = [..]` and `[[npc.<key>.exchange]]` with `with` and alternating `lines`. Bad routes and unknown
  partners fail `content-check`.
- **Server** (`world/npc.rs`): seeded RNG (`WorldConfig::seed`). An NPC walks a tile a beat, pausing between legs.
  A player acting on a mover follows it; it stops once they are within 5 tiles and lingers 8 beats after answering.
  Lone remarks every 40 to 100 beats; exchanges when the partner is within 5 tiles, a line every 5 beats.
- **Protocol 7:** `ServerMessage::Overhead { entity, text }`, sent to players who see the speaker.
- **Client:** the line floats over the speaker for a few seconds.
- **Review focus:** a mover walled in by its own route; two players addressing one NPC; an NPC addressed mid-exchange;
  speech from someone out of view; same seed giving the same town.

## Outcome of stage 3 (awaiting the verdict)
- Haulers, Ostrik and the watcher walk routes; the medic and fisher wander; Mara and Bel stay put.
- Simulated 30 minutes at the start tile: a line about every 7 seconds, a third from exchanges. Worst tick 8.5 ms (debug).
- Frame time with speech on screen: 10.3 ms at 1920x1080.
- Also fixed: the exporter tests reported success when one of them crashed.
- Spoken lines are drafts in `content/data/npcs.toml`. Reviewed by the author only.

## Stage 3 verdict
- Unprompted talk removed; people speak only when spoken to. This replaces the "overhead talk" goal above.
- WASD orbits the camera, as well as dragging and the arrows.

## Outcome of stage 4 (awaiting the verdict)
- Our own box-and-cylinder models for cargo, scales, workbench, cookfire, tower and scrap heaps; new awnings, counters,
  lockboxes, cots, benches, timetable, platform edge and burn barrels. No new third-party files.
- Townsfolk are the same two bodies repainted: more bodies need the pack files downloaded (backlog).
- Frame time at 1920x1080 at six spots: 7.5 to 8.6 ms.
- Reviewed by the author only.
