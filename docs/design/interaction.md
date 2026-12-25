# Interaction

You steer yourself (Steering, below) and act on things by click or key. What happens between hovering something and the server doing it.

**Spare clicks** (the user's idea, a leaning rather than a rule): when what the player means is clear, just do it; when
there is a real choice, ask rather than assume.

## Client
Code: `client/scripts/` (`world_view.gd`, `interaction.gd`, `context_menu.gd`, `ui/hover_tip.gd`, `cursors.gd` (one plain arrow), `message_box.gd`). Chat is in `docs/design/interface.md`.
- A **target** is a named object, an NPC or a ground item. Picking is a ray against a box around each model (no physics). Unnamed
  scenery is never a target.
- **Menu:** options of everything under the cursor (nearest first), Walk here, an Examine per target, Cancel. A combat
  level shows as "(level-N)".
- **Colours** (`Interaction.parts`, shared by menu and tooltip): verbs plain, people amber, objects pale teal, items
  orange, levels and the "use on" arrow dim.
- **Tooltip** beside the pointer says what a left click does, in the world and over carried items. Plain walking says
  nothing, except while using an item. Hidden under the menu, the `Esc` screen, interface editing, a drag, a camera
  turn or a pointer outside the game. It never takes the mouse.
- **Left click** does the first menu entry if it is an option, else walks if that is asked for (Steering). The tooltip and highlight show
  which. Only something with an option lights up; scenery you can merely examine does not. Hovering never marks the
  ground.
- **Click marks** (`ground_marker.gd`): corner brackets on a walk destination until arrival, none on a tile the walk
  cannot reach (the client asks the shared path finder; the character still walks as near as it can); on a chosen target,
  brackets round a person (following them) or an object until it answers (at least 0.6 s). Brackets slide out from the middle
  over 0.18 s on each new click. There is no flag in the world; the minimap still shows one.
- **Examine** is local: fixed text from the content the client already has.
- **Ground items** have Pick up and Examine; see `docs/design/items.md` for them and for Use.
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
- Round compass inside the top-left corner (red needle north; click to face north), run orb inside the top-right (a running
  figure, amber while running is on; click or `R`).
- Under the compass a folded-map button (the world map, also `M`; `interface.md`); under the run orb a plate with the
  computer's local time, `HH:MM`.
- Each map square is painted once, 4 pixels per tile, from the same map data as the world. Objects are drawn by shape,
  category and footprint; rails, the crossing boards and dead trees have their own look; unnamed scenery is left off.
- Dots: you white, townsfolk yellow, other players blue, and red for a tile with items (under the people); only what
  the server shows you.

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
- A script can take over an NPC's or object's option (`docs/design/scripting.md`). Unscripted replies are placeholders in
  `interaction.rs`.
- Wall pieces cannot have options yet; `content-check` refuses them until doors exist.

## People about town
Code: `server/src/world/npc.rs`; numbers are constants there.
- Acting on a mover follows it. It stops once you are within 5 tiles, and stays 8 beats after answering.
- Talk to gives the next of the NPC's lines (`says`), in order, in the message box and over their head. Only the player
  talking gets it, and nobody speaks unprompted (tried, and dropped as likely to grate). Scripted conversations are in
  `scripting.md`.

## Steering
Code: `client/scripts/steering.gd`, `mouse_look.gd`, `near_action.gd`, `camera_rig.gd`; `shared/src/steer.rs`; `server/src/world/steering.rs`. Why: ADR 0037.
- **Keys** (all can be changed): `W` `S` ahead and back, `A` `D` turn (step aside while the right button is held), `Q` `E` step aside, `Space` jump (for show), `V` dodge, `C` parry,
  `NumLock` keep running, `R` run or walk, `F` use what is in front of you, `Tab` next enemy.
- **Mouse:** left-drag looks round, right-drag steers, both run, the wheel zooms. A press let go where it was is a click: left acts on the
  thing under it, right opens the menu. A click on open ground lets go of the target; it walks there only with Settings > "Walk where the ground is clicked", or on a phone.
- **`F`** does the first option of the best thing within 2.6 m in front, named beside it. In a conversation it reads on.
- **Fighting:** `Tab` or a click picks the target; the first ability that needs one starts the fight. You strike whenever you are in reach, moving or
  not, and are never dragged along. Two dodges, each back after 4 seconds, shown as bars over the ability bar while one is spent.
  An ability pressed with nobody picked out takes the nearest enemy before you within 8 m.
- **Reading a blow:** an aimed one is an orange tile that fills, and flashes pale for the half second in which `C` turns it. A wide one is a striped red
  square with a border: get out of it. A good answer leaves the creature reeling, with "Open" over it. Heavy blows hang for a moment and kick the camera (Settings > Graphics).
- **Running is free.** 5 tiles a second, 2.8 backwards. Setting off ends what you were doing.
- **Camera:** 1.8 to 32 m behind you, comes round as you go, is brought in by ground and by standing walls. Trees and buildings in the way fade, and nothing is drawn right before the lens.

## Click to walk (the usual controls)
Settings > Graphics > Controls, while the user chooses (`docs/plans/2026-12-25-click-controls.md`); "Behind you" (Steering, above) and "Overhead" are the others. `rig.controls`.
- **Mouse:** a press acts at once. On the ground it walks; held there it goes on after the pointer, a new order at most every 0.2 s. Right opens the menu.
- **Camera:** `W A S D`, the arrows or a middle-drag turn and tilt it; 5 to 32 m, 14 m at 42 degrees to begin with. It never turns by itself. Walls bring it in only below 25 degrees.
- **Fighting:** an ability with nobody picked out takes the enemy nearest the pointer. `Space` or `V` dodges towards the pointer, and goes back in once the blow has landed. After a click
  away the next ability goes back in. What the server does with a step away: `combat.md`.

## Overhead (a trial)
Settings > Graphics > Controls > "Overhead", or `--overhead` for one run. Same code, by `rig.overhead`; plan: `docs/plans/2026-12-25-overhead-mode.md`. Client only.
- **Camera:** 6 to 16 m, tilted 25 to 50 degrees by how far it is. Never turns by itself; middle-drag turns it. Walls do not bring it in.
- **Running:** `W A S D` go by the screen, at full speed every way, and the body turns the way it runs. `Space` or `V` dodges: the way held, else towards the pointer. No jump.
- **Pointer:** a press acts at once. What is right under it comes first; else an enemy within 7% of the screen's height is meant. A targeted ability takes the enemy by the
  pointer, else keeps its target, else the nearest to the pointer within 8 m. `Tab` goes by the pointer too. We turn to whom we strike for a third of a second.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Core loop and interaction
- **Free movement, and a click acts.** Left-click = the entity's default option. Right-click = context menu
  listing every option with a colored entity name and level ("Attack **Scav Raider** (level-14)"), with
  *Walk here*, *Examine* and *Cancel* always available.
- Clicking an entity queues the interaction: walk until in range, then perform the action on the next valid
  tick.
- Every item, NPC and object has an **examine** text, written in-world in the region's tone.
- **Camera:** behind you, by the mouse; click the compass to face north. No free-fly camera.
- Ability keybinds 1–0 and -/= for bar 1; modifier keys for extra bars. **All keys rebindable.**
