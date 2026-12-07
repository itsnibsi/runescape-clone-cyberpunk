# Map format and exporter (M1 step 7a)

Status: **done 2026-12-07**.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [x]`) syntax.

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

---

# Implementation plan

**Tech:** existing crates only (`serde`, `toml`), GDScript, Godot 4.7.2. Executed inline, on `main` as before.

## Global constraints
- Tile `(x, y)` is Godot `(x + 0.5, h, -(y + 0.5))`. North is -z. Only `client/scripts/tile_space.gd` knows this.
- Tests first; Conventional Commits; `cargo test`, fmt and clippy green before each commit.
- Export output is LF and byte-stable.

## Review focus
1. A node dragged off the grid, tilted or scaled: the export fails and names the node, never rounds silently.
2. A rotated 2x2 object or wall: the server blocks exactly the tiles the editor shows (all four turns tested).
3. Tiles in a loaded map square that have no ground: blocked, not open.
4. A character saved on the old endless grid, now off the map: arrives at spawn.
5. A scene deleted or renamed but its export left behind: `--check` fails.

## Anchoring and the file
An object node sits on the centre of its anchor tile; a larger footprint extends east and north of it, and turns about it.
`rot` is quarter turns counter-clockwise (0-3). A wall is on the anchor's north edge at `rot = 0`, then W, S, E. A ground
node sits on the south-west corner of its rectangle. Exactly one player spawn exists across all maps.

```toml
version = 1
area = "test_yard"
spawn = { x = 32, y = 32 }

[ground]            # x, y: south-west tile. rows: northernmost first.
x = 16              # . none, d dirt, g gravel, c concrete, m grass, w water
y = 16
rows = ["dddd", "ddww"]

[[object]]
key = "object.chain_fence"
x = 20
y = 40
rot = 0

[[npc]]
key = "npc.dockhand_mara"
x = 30
y = 35
```

## Tasks

### Task 1: `shared::map`
**Files:** `shared/src/map.rs`, `shared/src/lib.rs`, `shared/src/content/{defs,load,mod}.rs`.
**Produces:** `ObjectShape { Solid, Wall }` as `ObjectDef::shape`; `map::load_maps(content_root: &Path, defs: &Defs)
-> Result<WorldMap, Vec<ContentError>>` with `WorldMap { collision: CollisionMap, spawn: TileCoord, areas: usize }`.
- [x] Failing tests: ground, water, off-ground in a loaded square (focus 3); solid footprint and wall edge at `rot` 0-3
  (focus 2); `blocks_walk = false`; errors for no maps, bad TOML, unknown field, version, unknown key, `rot = 4`, ragged
  rows, unknown surface, overlapping solids, object off ground, spawn or NPC on a blocked tile, spawn count not one,
  areas overlapping; a wall object that is not 1x1.
- [x] Implement. Commit `feat(shared): map loading and collision`.

### Task 2: Compass fix
**Files:** `client/scripts/{tile_space,world_view,entity_view,world_smoke}.gd`.
**Produces:** `TileSpace.to_world(tile: Vector2, height := 0.0) -> Vector3` (tile centre), `TileSpace.to_tile(world) -> Vector2i`.
- [x] Failing smoke: clicking above the player on screen, at yaw 0, walks to `own + (0, 3)`.
- [x] Implement. Commit `fix(client): north is up and the world is no longer mirrored`.

### Task 3: Authoring nodes, test yard and exporter
**Files:** `client/addons/map_export/{plugin.cfg,plugin.gd,exporter.gd,cli.gd,export_test.gd}`, `.../nodes/*.gd`,
`client/areas/test_yard.tscn`, `client/areas/pieces/{slag_heap,chain_fence,shed_wall}.tscn`,
`content/data/objects.toml` (`shed_wall`, shapes), `content/ids.lock`, `content/maps/test_yard.toml`, CI, `project.godot`.
**Produces:** `godot --headless --path client -s res://addons/map_export/cli.gd [-- --check]`; exit 0 or 1.
- [x] Failing `export_test.gd`: off-grid, tilted and scaled nodes, two spawns, empty key all give errors naming the node
  (focus 1); a small built scene gives exactly the expected text; `rotation.y` of 90 degrees exports `rot = 1`.
- [x] Implement, build the yard, export. `--check` fails on a differing or orphaned file (focus 5). Add both runs to CI.
  Commit `feat(client): map authoring nodes and exporter`.

### Task 4: Server and `content-check` use maps
**Files:** `server/src/{main,world/mod,world/demo}.rs`, `tools/content-check/src/main.rs`, test fixtures.
- [x] Failing tests: server refuses a broken map naming the file; `content-check` fails on one; a character saved off the
  map joins at spawn (focus 4).
- [x] Implement; `demo_map` goes, `open_map` stays for tests. Commit `feat(server): load the exported maps`.

### Task 5: Client shows the area
**Files:** `client/scripts/world_view.gd`; remove `grid.gdshader`.
- [x] Instance every scene in `res://areas/`; run all smoke tests; take and look at a screenshot.
  Commit `feat(client): render the authored area`.

### Task 6: Docs
`docs/design/maps.md` (how to edit and export), ADR 0008, CLAUDE.md §10/§12/§13, roadmap (7a/7b/7c), this outcome.

## Outcome
- Done. Differences: `demo.rs` stays as test fixtures (existing tests rely on its fence) and the server no longer uses it;
  exactly one player spawn across all areas rather than one per area.
- Reviewed by the author only (no separate reviewer).
