# Maps

Areas are Godot scenes in `client/areas/`. The client shows the scene; the server walks on its export in `content/maps/`.

## Editing an area
Open `client/areas/test_yard.tscn`. Nodes snap to the tile grid as you drag them. North is -z (up in the default top view).

| To | Do |
|---|---|
| Add or move a prop | Drag a scene from `client/areas/pieces/` into the area; duplicate and rotate (90 degree steps) |
| Change the ground | Move a ground node, or change its `size` and `surface`. Later siblings paint over earlier ones |
| Move where players start | Move `PlayerSpawn` (exactly one across all areas) |
| Place an NPC | A node with `map_npc_spawn.gd` and a `key` (not visible in the game yet) |

Then **Project > Tools > Export maps**, and restart the game. Commit the scene and `content/maps/` together; CI fails if
they differ. From a terminal: `godot --headless --path client -s res://addons/map_export/cli.gd [-- --check]`, then
`cargo run -p content-check`.

The CI smoke tests walk 3 tiles east and then 3 north from the player spawn, so keep that clear.

## Rules
- An object sits on the middle of its **anchor tile**. A bigger footprint extends east and north of it and turns about it.
  A wall stands on the anchor's north edge; quarter turns counter-clockwise move it to west, south, east.
- A tile with no ground is outside the map. Water blocks walking.
- What blocks comes from the object's definition (`shape`, `blocks_walk`, `blocks_projectiles`), never from the model.
  Build a new piece's model to match its definition: nothing checks that they agree.

## A new object
Add it to `content/data/`, run `cargo run -p content-check -- --write`, and make a piece scene whose root has
`addons/map_export/nodes/map_object.gd` and the new `key`.

## Not yet
Height, upper planes, roofs, doors, instances, loading by map square.
