# Data-driven client, piece catalogue and map palette (M1 step 7b)

Status: **design, awaiting approval**. The task list is added after approval.

Builds on `2026-12-07-map-format-and-exporter.md`. The town moves to 7c and the minimap to 7d.

## Intent
Building maps must stay comfortable with hundreds or thousands of pieces, and the game client should draw what the map
data says, as the server does, instead of loading editor scenes. Do both while there is only one small yard to convert.

## Goals
- Adding a piece is one catalogue entry and a model.
- Placing, walls and ground are done from a palette in the Godot editor, with undo.
- The client builds the world from `content/maps/`, square by square, and refuses a server whose maps differ.
- The test yard looks and blocks the same as it does now.

## Not in this step
Downloading maps from a server, instances, height and planes, draw batching, piece thumbnails, an editor outside Godot,
real art. Each goes to `docs/backlog.md` if it is not there.

## Approaches
**Client:** (a) load the editor scenes, as now: simple, but a second source of truth. (b) the server sends map data over
the game connection: never stale, but resends large unchanging data. (c) **chosen:** both read map files; the server sends
a fingerprint. This is close to how RuneScape does it, and downloading can be added later.

**Editor:** (a) **chosen:** our palette inside the Godot editor, which already has camera, selection, undo and saving.
(b) an edit mode in the game, or (c) a separate editor: more control, far more to build.

## Design

**Catalogue.** The `object` definitions are the catalogue. They gain:
- `model`: a scene or glTF file under `client/models/`. The model is built around the anchor tile, as now.
- `category`: for the palette (`fences`, `walls`, `salvage`).
- `name` and `examine` become optional, but only together. Without them the object is **scenery**: drawn and possibly
  blocking, with no menu or examine text.

One generic map node holds a content key and shows the catalogue's model. The per-object piece scenes become plain models.
GDScript reads the catalogue through `client-ext`, which uses the same `shared` loader as the server, so there is no
second TOML parser. A headless check fails if a model sticks well outside the tiles its definition covers.

**Map squares.** The exporter merges all area scenes and writes one file per 64x64 square,
`content/maps/<sx>_<sy>.toml` (format version 2). An area may span squares and two areas may share one. Overlapping ground
between areas is an export error. The one player spawn is recorded in the square that contains it.

**Client.** It loads the square the player is in and its eight neighbours, drops the rest, and builds ground and models
from them. It no longer loads anything in `client/areas/`.

**Fingerprint.** `shared` computes one from the maps and object definitions, independent of line endings. The server
sends it at login (protocol version 3). A client with a different one disconnects and says that its maps differ.

**Palette** (a dock in the Godot editor, active when an area scene is open):

| Tool | Use |
|---|---|
| Place | Pick from a searchable list by category; a preview follows the cursor; `R` turns it; click places |
| Wall line | With a wall piece, drag along tile edges to place a run |
| Ground | Pick a surface and drag a rectangle |

Everything it creates is an ordinary node: select, move, delete and undo work as usual. A building you want to reuse is
saved as its own scene and placed several times; the exporter already looks inside.

## Order
1. Catalogue, generic node, map squares, data-driven client and fingerprint. The game works at the end of this.
2. The palette.

## Tests
- Failing tests first: optional name and examine, missing model, square splitting at borders and negative coordinates,
  fingerprint (same across line endings, changes with a map or definition), version mismatch at login.
- Exporter tests for merging areas and overlaps; a model bounds check.
- Smoke: the client builds the yard from data, and loads and drops squares.
- Palette: its placement logic is tested headless; the mouse handling you and I try by hand.

## Done when
F5 shows the same yard built from data, and you can draw a new stretch of fence from the palette, export, and be stopped
by it.

## Left to the builder
Dock layout, field and class names, the fingerprint algorithm. Recorded as ADR 0009, which replaces the "client renders
the scene" decision in 0008.
