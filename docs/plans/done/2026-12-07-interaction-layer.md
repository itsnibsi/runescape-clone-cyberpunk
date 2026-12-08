# Interaction layer (M1 step 8)

Status: **built 2026-12-07**, awaiting your try-out.

## Intent
The yard is something you can only walk around. Make it something you can poke at: see what a thing is, choose what to do
with it, and walk up to do it, with the tick rhythm deliberate and readable (CLAUDE.md §1 pillar 5, §5.1).

## Goals
- Right-click menu: the target's options, Walk here, Examine, Cancel. Left click does the first option, or walks.
- Hover: the target is highlighted, the cursor changes, and a line top-left says what a left click will do.
- Mara stands in the yard, as a simple coat-and-head figure. Players get the same figure in another colour.
- Choosing an option walks you into reach, then acts. The server decides both.
- Run energy: drains while running, comes back otherwise, survives logout.

## Not in this step
Dialogue and salvaging (steps 11, 12). Rigged, animated characters (8b, straight after). NPC movement and AI. Menus on
other players. Options on wall pieces (needed with doors). Weight and Parkour effects on energy. The real chat window and
orbs (step 9). Minimap.

## Approaches
Who handles "walk there, then act":
- **The server holds the pending action (chosen).** One intent, "do option N on that". It stays authoritative and later
  works unchanged for combat and scripts.
- The client walks there, then asks to act. Less server code, but two round trips, and the client decides when you are in
  range.
- Wait for Luau scripting and do it all as scripts. No throwaway handlers, but nothing to click until step 11.

## Design

### Menu and hover
- Everything under the cursor is listed, nearest first: its options, then Walk here, then an Examine line per thing, then
  Cancel. Names are coloured (people amber, objects pale teal). A combat level shows as "(level-N)"; Mara has none.
- Picking is a ray against a box around each model; no physics bodies. Unnamed scenery is ignored.
- Highlight is a faint overlay on the model. Cursors are our own drawings: arrow, talk, use.
- **Examine is instant and local.** It is fixed text the client already has, so it needs no server and no walking.

### Reaching and acting
- **In reach:** on a tile touching the target's side (not diagonally), with no wall between. You may stand on an object
  that does not block. Standing on Mara's tile, you step off first.
- The path goes to the closest in-reach tile. With none, you walk as near as you can and get "I can't reach that."
- The action happens on the first tick that *starts* with you in reach: the tick after arriving, or at once if you were
  already there. A new walk or action cancels the old one.
- Until their systems exist: Talk to gives "Mara is busy counting." and Salvage gives "You have nothing to salvage with
  yet." Mara turns to face you.
- NPCs do not block movement.

### Server and protocol (version 4)
- NPCs come from the map's spawns and share one entity id space with players, with the same interest radius.
- An entity announcement says whether it is a player (name) or an NPC (content id).
- New intents: act on an NPC (entity, option) and on an object (object id, tile, option). The server rejects anything
  that is not there, not visible to you, or has no such option.
- New server messages: a game message line, and your run energy when it changes.
- The map fingerprint also covers NPC definitions, so menus cannot disagree with the server.

### Run energy
- Held by the server, 0 to 100% with finer steps underneath.
- A tick in which you move two tiles costs 0.67%: about 150 ticks (90 s) from full.
- Any other tick returns 0.45%, walking included: full again in a little over two minutes.
- At zero you walk and the run toggle switches off.
- Saved with the character (snapshot schema 2; old saves start full).
- Shown as a number in the status line until the orbs exist.

### Message box
A plain panel bottom-left with the last few lines. Step 9 replaces it.

## Examine drafts (edit freely)
| Object | Name | Examine |
|---|---|---|
| `oil_drum` | Oil drum | Empty, but it remembers what it held. |
| `rusty_drum` | Rusted drum | More rust than drum at this point. |
| `tyre_stack` | Tyre stack | No two match. None would pass inspection. |
| `crate` | Crate | Stencilled for somewhere that stopped taking deliveries. |
| `jerrycan` | Jerrycan | Something sloshes. Probably not what the label says. |
| `covered_car` | Covered car | Someone still believes they'll get it running. |
| `yard_lamp` | Yard lamp | Sodium orange. It hums when the grid is feeling generous. |
| `pine` | Pine | Grew up while nobody was looking. |
| `pine_small` | Young pine | Born after the collapse. Seems fine about it. |
| `broadleaf` | Broadleaf | Its roots are slowly winning an argument with the concrete. |
| `dead_tree` | Dead tree | Whatever was in the soil, it drank first. |

Grass tufts stay unnamed.

## Tests (written first)
- Reach rules and path-to-reach, including walls, blocked-in targets and rotated footprints.
- Pending actions over ticks: timing, cancelling, bad or out-of-view targets.
- NPCs entering and leaving view.
- Energy drain, return, running out, and the schema 1 to 2 migration.
- Protocol round trips, and one TCP test that talks to Mara.
- The world smoke test opens a menu on Mara and gets her line. Looks are checked with a screenshot and by you.

## Done when
You press F5, right-click Mara, examine them, choose Talk to, watch yourself walk over and get an answer, and can run
until you can't.

## Left to the builder
Exact figure shape, colours, cursor art, message wording for rejects, file layout, how content ids reach the client.

Docs to update with the code: new `docs/design/interaction.md`, `tick-order.md`, `protocol.md`, `persistence.md`,
`content.md`, the roadmap (adds 8b) and CLAUDE.md §10, §12 and §13.

---

# Implementation plan
Executed inline on `main`. Tests first for shared and server logic; one commit per task.

## Interfaces
- `shared::reach`: `Footprint { x, y, width, length }` (south-west tile and extents), `Footprint::of_object(def, x, y, rot)`,
  `in_reach(map, at, footprint, standable) -> bool`. `shared::pathfinding::find_path_to(map, from, nearest_to, goal)`.
- Protocol 4: `EntityState { id, position, kind }`, `EntityKind::{Player { name }, Npc { npc }}`; appended
  `ClientMessage::{InteractNpc { entity, option, run }, InteractObject { object, x, y, option, run }}` and
  `ServerMessage::{GameMessage { text, speaker: Option<u32> }, RunEnergy { energy: u16 }}` (0 to 10000).
- `server::world::scene::Scene::new(content, world_map)`: NPC spawns and the objects that have options.
  `World::with_scene(cfg, collision, scene)`; `ServerConfig::scene`. NPC ids come from the entity counter first.
- Constants: `RUN_ENERGY_MAX` 10000, `RUN_DRAIN_PER_TICK` 67, `RUN_REGEN_PER_TICK` 45.

## Review focus
1. Choosing an action while running elsewhere redirects at once and drops the old action.
2. A made-up entity, object, tile or option index is ignored and does not cancel what you were doing.
3. Spamming actions still costs one pathfind per player per tick.
4. A save from before this step, or with energy out of range, loads full or clamped.
5. A menu opened at a screen edge stays on screen.

## Tasks
1. Reach rules and path-to-goal (`shared`).
2. Protocol 4, NPCs in the world, walls may not have options, fingerprint covers NPCs, examine texts.
3. Pending interactions and game messages (`server`).
4. Run energy and snapshot schema 2.
5. Client library: intents, events, NPC and object definitions (`client-ext`).
6. Godot: figures, picking, menu, hover and cursors, message box, energy readout, smoke test, screenshot.
7. Docs.

## Outcome
- Built as designed. One ruling beyond it: actions on objects have no distance limit (NPCs must be in view), because the
  client draws objects far beyond the interest radius and they are fixed public data.
- Frame cost of hover picking: 0.09 ms with 358 named objects (GTX 1070, 1280x720, debug build).
- Boxes are coarse: clicking the ground under a tree's crown picks the tree. Walking still works, since trees have no
  options.
- One commit (`486461e`) went in while some socket tests still expected the old messages; `1d7c6d2` fixes them.
- Reviewed by the author only.
