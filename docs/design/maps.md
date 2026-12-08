# Maps

Areas are Godot scenes in `client/areas/`, and they are only for editing. The exporter turns them into
`content/maps/<sx>_<sy>.toml`, one file per 64x64 map square. **The server and the game client both read those files**;
neither reads the scenes.

## Editing an area
Build the extension first (`cargo build -p client-ext`), then open `client/areas/junction.tscn` (the town, `docs/world/junction.md`). North is -z (up in the
top view).

The **Map palette** dock:

| Tool | Use |
|---|---|
| Place | Pick a piece (search or filter by category); a preview follows the cursor; `R` turns it; click places |
| Wall line | Pick a wall piece and drag along tile edges |
| Ground | Pick a surface and drag a rectangle |
| Off | Select, move, duplicate and delete as usual. `Esc` switches back to this |

Everything placed is an ordinary node: undo works, and nodes snap to the tile grid when dragged. Later ground nodes paint
over earlier ones. To reuse a building, select its nodes, *Save Branch as Scene*, and instance that scene.

- **Player start:** move `PlayerSpawn` (exactly one across all areas).
- **Item:** a node with `map_item_spawn.gd` and a `key`; it lies there and returns after being picked up.
- **NPC:** a node with `map_npc_spawn.gd` and a `key`; it stands there in the game. One defined `in_water` (a fishing
  spot) goes on a water tile and stays put. To get it moving, set `wander` (a
  radius) or add `map_waypoint.gd` child nodes as a route, walked in child order and looped. `content-check` refuses a
  stop that is blocked or cannot be walked to.

Then **Project > Tools > Export maps** and restart the game. Commit the scene and `content/maps/` together; CI fails if
they differ. From a terminal: `godot --headless --path client -s res://addons/map_export/cli.gd [-- --check]`, then
`cargo run -p content-check`.

The CI smoke tests walk 3 tiles east and then 3 north from the player start, so keep that clear.

## A new piece
1. Put the model (`.tscn`, `.glb` or `.gltf`) in `client/models/`. Its origin is the middle of the **anchor tile**; a
   bigger footprint extends east (+x) and north (-z). A wall stands on the north edge of the anchor.
2. Add an `[object.*]` entry in `content/data/` with `model`, and `category`, `width`, `length`, `shape` as needed.
   Leave out `name` and `examine` for pure scenery.
3. `cargo run -p content-check -- --write`, then **Reload catalogue** in the dock.

`cli.gd -- --check` fails on a missing model, or one reaching more than a quarter tile past its footprint. In the game a
missing model shows as a magenta box. Models that build their meshes in a script (trees, grass tufts) are not
bounds-checked: their canopies overhang on purpose.

## Look
Stylised rather than realistic: modest shapes, small flattened textures (`client/tools/stylize_textures.gd`, run after
adding third-party art). After sundown: dim blue dusk, with the sodium yard lamps as the main light. Fires and burn barrels smoke and waver
(`client/scripts/flicker.gd`); a few lamps waver now and then.

## Rules
- Quarter turns only, counter-clockwise, about the anchor. A wall goes north, west, south, east.
- A tile with no ground is outside the map. Water blocks walking.
- What blocks comes from the definition (`shape`, `blocks_walk`, `blocks_projectiles`), never from the model.
- Two areas may share a map square but not a tile of ground.

## Client and server agreement
At login the server sends a fingerprint of its maps and object and NPC definitions; a client with another one refuses to join.
The client draws the map square the player is in and its eight neighbours.

## Not yet
Height, upper planes, roofs, doors, instances, downloading maps from a server, draw batching, piece thumbnails.
