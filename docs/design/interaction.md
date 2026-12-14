# Interaction

Point-and-click: what happens between hovering something and the server doing it.

**Spare clicks** (the user's idea, a leaning rather than a rule): when what the player means is clear, just do it; when
there is a real choice, ask rather than assume.

## Client
Code: `client/scripts/` (`world_view.gd`, `interaction.gd`, `context_menu.gd`, `ui/hover_tip.gd`, `cursors.gd` (one plain arrow), `message_box.gd`). Chat is in `docs/design/interface.md`.
- A **target** is a named object or an NPC. Picking is a ray against a box around each model (no physics). Unnamed
  scenery is never a target.
- **Menu:** options of everything under the cursor (nearest first), Walk here, an Examine per target, Cancel. A combat
  level shows as "(level-N)".
- **Colours** (`Interaction.parts`, shared by menu and tooltip): verbs plain, people amber, objects pale teal, items
  orange, levels and the "use on" arrow dim.
- **Tooltip** beside the pointer says what a left click does, in the world and over carried items. Plain walking says
  nothing, except while using an item. Hidden under the menu, the `Esc` screen, interface editing, a drag, a camera
  turn or a pointer outside the game. It never takes the mouse.
- **Left click** does the first menu entry if it is an option, else walks. The tooltip and highlight show
  which. Only something with an option lights up; scenery you can merely examine does not. Hovering never marks the
  ground.
- **Click marks** (`ground_marker.gd`): corner brackets on a walk destination until arrival, none on a tile the walk
  cannot reach (the client asks the shared path finder; the character still walks as near as it can); on a chosen target,
  brackets round a person (following them) or an object until it answers (at least 0.6 s). Brackets slide out from the middle
  over 0.18 s on each new click. There is no flag in the world; the minimap still shows one.
- **Examine** is local: fixed text from the content the client already has.
- **Ground items** are targets too, with Pick up and Examine, and light up like anything usable. See
  `docs/design/items.md` for them and for Use.
- **Facing:** when an action is answered the server sends `Facing` for the actor (towards the nearest tile of the
  target) and, for an NPC, for the NPC (towards the actor), to everyone who sees them. The client only turns the view.

## Minimap
Code: `client/scripts/minimap.gd`, `minimap_painter.gd`, `minimap_math.gd`.
- A window like any other (`docs/design/interface.md`), top-right by default, turning with the camera; a bigger window
  shows more of the town. Left click walks (running if run is on), scroll zooms it. Other buttons do
  nothing and never reach the world; with a context menu open, a left click elsewhere only closes the menu. The menu
  also closes on any key, right click, scroll, camera drag, the pointer wandering off or the game losing focus, and
  those still do their job.
- The compass and orb are 32 px and quiet, in the same steel and see-through face as the window frames.
- Round compass inside the top-left corner (red needle north; click to face north), run orb inside the top-right (percentage over
  a faint running figure, amber while running is on; click or `R`).
- Under the compass a dim folded-map button (the world map, not built yet; its tooltip says so); under the run orb a plate
  with the computer's local time, `HH:MM`.
- Each map square is painted once, 4 pixels per tile, from the same map data as the world. Objects are drawn by shape,
  category and footprint; rails, the crossing boards and dead trees have their own look; unnamed scenery is left off.
- Dots: you white, townsfolk yellow, other players blue, and red for a tile with items (under the people); only what
  the server shows you (15 tiles).

## Server
Code: `server/src/world/interaction.rs`, `scene.rs`; reach rule in `shared::reach`.
- `Scene` is built at startup from the content and maps: NPC spawns, and objects that have options.
- An intent is checked first: the NPC must be one you see; the object must be there, on your plane; the option must
  exist. Anything else is ignored and does not disturb what you were doing. Objects have no distance limit (they are
  fixed public map data, and the client draws them from far off).
- **In reach:** a tile touching a side of the footprint (not a corner) with no wall between; standing inside it only for
  things that do not block. NPCs never block.
- **Across a counter:** a person (not a thing) is also in reach from straight across an object marked `reach_over`.
- The option **Bank** opens the bank, and **Trade** the NPC's shop (`docs/design/items.md`).
- The path goes to the closest in-reach tile. The action fires once you are in reach with no step still under way:
  as the last step ends, or on the next tick if you are already there. With no way there, you walk as near as you can and are told "I can't reach that."
- A new walk or action replaces the pending one.
- A script can take over an NPC's option (`docs/design/scripting.md`); Mara's Talk to does. Other replies are placeholders in `interaction.rs`.
- Wall pieces cannot have options yet; `content-check` refuses them until doors exist.

## People about town
Code: `server/src/world/npc.rs`; numbers are constants there.
- Acting on a mover follows it. It stops once you are within 5 tiles, and stays 8 beats after answering.
- Talk to gives the next of the NPC's lines (`says`), in order, in the message box and over their head. Only the player
  talking gets it, and nobody speaks unprompted (tried, and dropped as likely to grate). Real dialogue is step 11.

## Run energy
`R` switches between walking and running at once, including on the way somewhere; the destination and any pending action stay.
Server-held, 0 to 10000 (hundredths of a percent), saved with the character. A beat of running (two tiles) costs 67, taken per tile;
every beat spent not running returns 45. At zero the run stops until asked for again, and the client switches its toggle off. Values are
constants in `shared::constants`. Carried weight raises the cost (`items.md`); Parkour does not affect it yet.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Core loop and interaction
- **Classic point-and-click.** Left-click = walk, or the entity's default option. Right-click = context menu
  listing every option with a colored entity name and level ("Attack **Scav Raider** (level-14)"), with
  *Walk here*, *Examine* and *Cancel* always available.
- Clicking an entity queues the interaction: walk until in range, then perform the action on the next valid
  tick.
- Every item, NPC and object has an **examine** text, written in-world in the region's tone.
- **Run energy** drains while running and regenerates at rest. Weight and agility affect it.
- **Camera:** orbit with middle-mouse drag, WASD or arrow keys, scroll to zoom (clamped), click the compass to face
  north. No free-fly camera.
- Ability keybinds 1–0 and -/= for bar 1; modifier keys for extra bars. **All keys rebindable.**
