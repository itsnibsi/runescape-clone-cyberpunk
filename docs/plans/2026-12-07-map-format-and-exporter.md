# Map format and exporter (M1 step 7a)

Status: **design, awaiting approval**. The task list is added after approval.

## Intent
Areas are Godot scenes. The server gets its map from an export of those scenes, and the client shows the same scenes, so
what you see is what you can walk on. Claude builds the first version of the world; the user reshapes it in the editor
later, so editing must be ordinary drag, rotate and duplicate.

## Goals
- Draw and edit a small test yard in the editor, export it, and walk around it in the game.
- Collision comes from what is placed. Nobody paints collision by hand.
- A stale or broken export is caught by CI, not by walking through a wall.

## Not in this step
The real rail-junction area and third-party assets (7b). Minimap (7c). NPCs appearing in the world, object menus and
examine (step 8). Terrain height, upper planes, roofs, doors, instances, streaming by map square.

## Approaches
| Way of authoring | For | Against |
|---|---|---|
| **Placed nodes (chosen):** ground rectangles and prop pieces, snapped to tiles | Readable scene files that both of us can edit; no special painting tool | Irregular ground takes several rectangles |
| Godot `GridMap` painting | Built-in brush | Cells are stored as packed numbers Claude cannot write or review by hand; poor for walls on tile edges |
| Text tile layout that generates the scene | Easiest for Claude | The editor stops being where the world is edited (against CLAUDE.md §2) |

## Design

**Authoring** (`client/areas/test_yard.tscn`, pieces in `client/areas/pieces/`). Four node types:
- **Ground:** a rectangle of tiles with a surface (dirt, gravel, concrete, grass, water). Later siblings paint over earlier.
- **Object:** a piece scene (the model) carrying a content key. Rotates in 90 degree steps.
- **NPC spawn:** a content key and a tile.
- **Player spawn:** one per area.

Tiles with no ground are outside the map and blocked.

**Export.** `client/addons/map_export/`: one GDScript exporter, run by an editor menu entry or headless from the command
line. It writes `content/maps/<area>.toml`: ground rows, object placements, NPC spawns, player spawn. It only records what
is placed and fails on anything off the tile grid. Output is sorted, so the same scene always gives the same bytes.

**Collision** is worked out in Rust (`shared::map`), from the export plus the content definitions:
- Water is blocked and flagged as water.
- A solid object blocks its `width` x `length` footprint, turned by its rotation.
- A wall object blocks one edge of its tile. This needs a new object field, `shape = "solid" | "wall"` (default solid);
  `object.chain_fence` becomes a wall.

**Checks.** `content-check` also loads maps: unknown keys, overlapping solid objects, spawns on blocked tiles. CI exports
again and fails if the committed file differs.

**Server.** Loads every map in `content/maps/` at startup and takes the spawn tile from it, replacing `demo_map()`. Tests
keep their open map. A saved character standing somewhere now blocked already goes to spawn.

**Client.** `world_view.gd` instances the area scene in place of the grid shader ground. Same orbit camera and clicking.

**Compass fix.** The client currently draws server tile `(x, y)` at `(x, z = y)`. The server says +y is north, but the
camera's default view looks toward -z, so the world is drawn mirrored. Nobody can tell on a blank grid. It becomes
`z = -y` before any map is authored: north is up, east is right.

**Placeholders.** Simple coloured shapes for slag heap, fence and a shed wall. Real kits arrive in 7b.

## Tests
- Failing tests first for `shared::map`: parsing, rotation of footprints and walls, water, off-map tiles, every error above.
- Server: starts from an exported map; refuses a broken one with the file named.
- Godot headless: exporting `test_yard` reproduces the committed file; a screen click north of the player walks north.

## Done when
You can press F5, walk round a fenced yard with a slag heap and a pond, move the fence in the editor, export, and the
new fence is what stops you.

## Left to the builder
File field names, piece script names, test yard layout. The loader and export format get ADR 0008.
