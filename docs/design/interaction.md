# Interaction

Point-and-click: what happens between hovering something and the server doing it.

## Client
Code: `client/scripts/` (`world_view.gd`, `interaction.gd`, `context_menu.gd`, `cursors.gd`, `message_box.gd`).
- A **target** is a named object or an NPC. Picking is a ray against a box around each model (no physics). Unnamed
  scenery is never a target.
- **Menu:** options of everything under the cursor (nearest first), Walk here, an Examine per target, Cancel. Names are
  amber for people and pale teal for objects; a combat level shows as "(level-N)".
- **Left click** does the first menu entry if it is an option, else walks. The hover line, cursor and highlight show
  which.
- **Examine** is local: fixed text from the content the client already has.

## Server
Code: `server/src/world/interaction.rs`, `scene.rs`; reach rule in `shared::reach`.
- `Scene` is built at startup from the content and maps: NPC spawns, and objects that have options.
- An intent is checked first: the NPC must be one you see; the object must be there, on your plane; the option must
  exist. Anything else is ignored and does not disturb what you were doing. Objects have no distance limit (they are
  fixed public map data, and the client draws them from far off).
- **In reach:** a tile touching a side of the footprint (not a corner) with no wall between; standing inside it only for
  things that do not block. NPCs never block.
- The path goes to the closest in-reach tile. The action fires once you are in reach with no step still under way:
  as the last step ends, or on the next tick if you are already there. With no way there, you walk as near as you can and are told "I can't reach that."
- A new walk or action replaces the pending one.
- Replies are placeholders in `interaction.rs` until Luau dialogue (step 11) and skills (step 12).
- Wall pieces cannot have options yet; `content-check` refuses them until doors exist.

## People about town
Code: `server/src/world/npc.rs`; numbers are constants there.
- Acting on a mover follows it. It stops once you are within 5 tiles, and stays 8 beats after answering.
- NPCs make a remark (`says`) every 40 to 100 beats. With an `exchange` partner within 5 tiles they may talk instead, a
  line every 5 beats; walking up to either cuts it short.
- Lines float over the speaker (`Overhead`), seen only by players who see them. They do not go to the message box.

## Run energy
`R` switches between walking and running at once, including on the way somewhere; the destination and any pending action stay.
Server-held, 0 to 10000 (hundredths of a percent), saved with the character. A beat of running (two tiles) costs 67, taken per tile;
every beat spent not running returns 45. At zero the run stops until asked for again, and the client switches its toggle off. Values are
constants in `shared::constants`. Weight and Parkour do not affect it yet.
