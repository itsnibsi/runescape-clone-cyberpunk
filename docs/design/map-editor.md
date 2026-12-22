# Map editor

The spec for the in-game editor. Plan and build order: `../plans/2026-12-22-map-editor.md`. Map format: `maps.md`.

Shape: a client mode in debug builds against the local child server. It edits an in-memory **document** (Rust), saves
`content/maps/*.toml`, then sends `::reload maps`. No per-edit network protocol.

## Who and why
One author (the user, later helpers) who builds towns, interiors and tower floors, and tests each change by playing.
The bar: no hand-edited TOML, no lost work, no broken map that only shows up at the next start.

| Workflow | Actions (after `F4` enters the editor) |
|---|---|
| Place a prop | `/`, type 3 letters, `Enter`, click: 4 + typing. A recent one: 1 click in the hotbar, 1 on the map |
| Six identical lamps in a row | pick, `Shift`+drag a line, `[` `]` set the spacing: 1 drag |
| Build a 10 x 8 room | `3`, pick wall, drag the rectangle: 3 |
| Put a door in it | pick the door, click the wall edge (replaces the wall): 2 |
| Lay a road 4 wide | `4`, pick surface, `]` `]` `]` for size, `Shift`+drag: 6 |
| Mirrored tower floor | `M`, click the axis: 2. Everything after is done once for both wings; `Alt` edits one |
| Mirror what is already built | select, `Shift+F`: 2 |
| A lamp that comes with Lights | select, inspector "appears when" `var.town_stage` 1: 3. Or pick the stage first and place |
| Trace a paper plan | View > Reference image, pick it, drag to fit: 4 |
| Make the town safe | `7`, drag the rectangle: 2 |
| Start a new district | File > New region, drag over squares, pick surface: 4 |
| Swap every old wall for a new one | right-click it > Replace all, pick, `Enter`: 4 |
| Furnish a second room like the first | drag a box, `Ctrl+C`, `Ctrl+V`, `R`, click: 5 |
| Save that room as a stamp | select, `Ctrl+G`, name, `Enter`: 3 + typing |
| A person who strolls | `6`, pick, click, set wander in the inspector: 4 |
| A patrol | select the NPC, `P`, click each stop, `Enter`: 3 + one a stop |
| A cellar under a house | `PageDown`, `Ctrl+N` (new level), paint floor, place `ladder_up`; the pair check asks for the hatch above |
| Fix a mistake | `Ctrl+Z` |
| Fix a broken rule | click its row in Problems: the camera flies there and selects it |
| Try it | `F5`: saves, reloads the server, stands you on the tile under the cursor. `F4` returns to the same view |

## Releases
Ranked: within a release, higher first.

**R1, a town and a tower floor.** All of it must feel finished.
1. Document with full undo, lossless save, a guard on unsaved changes, refusal to overwrite files changed on disk.
2. Editor mode: free camera, top-down toggle, grid, tile cursor, ghost preview that is red where it may not go.
3. Palette: search, categories, thumbnails, recent, favourites; objects, NPCs and items.
4. Select: click, box, add and remove, move, rotate, duplicate, delete, nudge; inspector with every field.
5. Walls by dragging lines and rooms; click an edge to replace or erase.
6. Ground brush and rectangle and flood fill; height raise, lower, flatten, smooth.
7. Mirror tool: east-west, north-south or both, live.
8. Copy, paste and named stamps (with the ground, if asked); reflect the selection across the axis.
9. Levels: switch, create, ghost of the level below.
10. NPC wander and routes, item spawns, player spawn.
11. Live validation on the map and in a list; overlays for blocked tiles and walls.
12. Play from here.
13. Stages: "appears when / until" on objects and people, a toolbar Stage view, condition-aware overlap checks.
14. Tracing and measuring: reference-image underlay, size and axis readouts while dragging, a measure tool.
15. Shapes: filled or outline rectangles, polygon ground fill, lines with width; grey wall, door, fence, solid blocks.
16. Safe zones; new region of several squares; replace all of X with Y; crash-recovery journal.

**R2, speed.** Built 2026-12-22. Command palette; scatter brush (random turn, nudge, scale within limits) for clutter;
mirrored model variants (`mirror_of` in data); budget meter (the `square_check.gd` limits); hide or lock layers.

**R3, depth.** Trigger areas with their Luau script panel; a whole-world overview that opens any square; prefabs that
stay linked (edit one, all follow); side-by-side diff against the last commit; generators (building shell, road).

**Not doing:** model editing, the City's `district.json` (looks only, hand-made), multi-user editing, editing a remote
server.

## Screen
```
+----------------------------------------------------------------------------------------------+
| File  Edit  View   [1][2][3][4][5][6][7 Zone][8 Measure][M Mirror][Stage: All v]  [F5] |
+--------------+----------------------------------------------------------------+--------------+
| / search...  |                                                                | INSPECTOR    |
| All Walls .. |                                                                | object.crate |
| [th][th][th] |                  viewport: the game's own look,                | tile 41, 17  |
| [th][th][th] |                  grid, ghosts, mirror line,                    | turn  [0]    |
| [th][th][th] |                  problem markers, footprints                   | nudge [0][0] |
| Stamps       |                                                                | yaw [0] %    |
|  bank  clinic|                                                                |--------------|
| Recent       |                                                    [minimap]   | PROBLEMS 2   |
|              |                                                                | ! off ground |
+--------------+----------------------------------------------------------------+--------------+
| [hotbar 1-9]   tile 41,17  level 0  square 0_0  | 2 squares unsaved | Undo: Place 3 crates   |
+----------------------------------------------------------------------------------------------+
```
Built from `ui_theme.gd` and `ui/widgets/`; panels collapse (`F11` hides all). Each tool shows its options in a strip
under the toolbar, and the status bar says what the next click does. Minimum window 1024 x 640.

## Keys
| Keys | Does |
|---|---|
| `F4` / `F5` | editor on or off / play from the cursor |
| `F6` | the definition of what is selected, in the data editor |
| `W A S D`, middle drag / wheel | pan / zoom to the cursor |
| `Q` `E` / right drag / `T` | turn 45 degrees / orbit / top-down toggle |
| `Home` | frame the selection |
| `1` to `9` / `Shift+1` to `9` | tools: select, place, wall, ground, height, people, zone, measure, scatter / hotbar slot |
| `Ctrl+P` | command palette: every command and tool, "Place ..." for everything there is, or a tile ("120, 34") |
| `/` | search the palette; up and down choose, `Enter` takes it |
| `F8` | go to the next problem, errors first |
| `I` / `Alt` held | pick up what is under the cursor (key, turn, surface) / edit one side of a mirror |
| `R` / `Shift+R` | turn the ghost or selection left / right |
| `Shift`+drag / `Ctrl`+click | line or rectangle / add or remove from selection |
| click again / `Alt`+click | select what is behind, on the same spot / list everything under the pointer |
| arrows | move the selection one tile; with `Ctrl`, nudge 5 cm |
| `[` `]` / `F` | brush size, line width or spacing / filled or outline |
| `G` | polygon: click corners, `Enter` fills |
| `X` (held) / `Del` | erase with the current tool / delete selection |
| `M` / `Shift+F` | mirror on or off (`Shift+M` moves the axis) / reflect the selection |
| `Ctrl+Z` / `Ctrl+Y` | undo / redo |
| `Ctrl+C X V D` / `Ctrl+G` | copy, cut, paste, duplicate / save as stamp |
| `PageUp` `PageDown` / `Ctrl+N` | level / create this square on this level |
| `O` | overlays: blocked, walls, heights |
| `Ctrl+S` | save and reload the server |
| `Esc` | drop the ghost, then the selection, then ask to leave |

While the editor is on it takes all input; the game HUD is hidden and the game camera locked.

## Rules of the tools
- **Walls** are one-tile pieces on an edge (`rot` 0 north, 1 west, 2 south, 3 east). A room's walls belong to the tiles
  inside it. One edge holds one wall, whichever neighbour owns it: placing replaces.
- **Mirror.** The axis is stored doubled (`axis2`), so it can lie on a tile line or through a tile's middle. East-west:
  tile `x' = axis2 - x - 1`, corner `x' = axis2 - x`, turn 1 and 3 swap, `yaw` and east `nudge` negate. North-south the
  same in y, turn 0 and 2 swap, `yaw` negates. The anchor is chosen so the footprint is the exact reflection. Models
  are not flipped, so a lopsided one keeps its handedness unless it has a left-handed form: an object with
  `mirror_of = "object.<other>"` (same width, length and shape). The mirror swaps the two, either way. With the same
  `model` it is drawn as that one's mirror image (a node of its own, never batched). Editing with mirror on applies to the twin if there is one;
  an entry on the axis is its own twin and is not doubled. Twins of the selection are outlined. Holding `Alt` edits one
  side only. **Reflect** copies the selection across the axis (turns as above), skipping what already has a twin. The axis
  is saved per square.
- **Shapes.** Ground, walls, objects and zones share one gesture set: drag a rectangle (`F` filled or outline), a line
  (`[` `]` width), and for ground a polygon. While dragging, a label shows width x height and each side's tile distance
  to the axis. **Measure** (`8`) reads length in tiles and metres and stays until the next click.
- **Stages.** A placed object or NPC may carry `var`, `from` and `until`: it is there while `var >= from` and
  `var < until`, either bound optional; neither means always (`maps.md`, "Appears when"). Only vars the client is told of
  (`sync = true`) are offered. `cleared_by` stays as it is, on the definition. The inspector says "appears when" and "until". The toolbar Stage list (a var, then a value or All) shows the world at
  that value with the rest ghosted, and can give new entries its `from`.
- **In hand.** The turn stays from one pick to the next until the hand is emptied or takes up something with a turn of
  its own. Spacing is remembered for each kind of thing.
- **Scatter** (`9`). Drag, size with `[` `]`: of a hundred tiles gone over, `Density` get something from the mix (what is
  in hand, or several added to it), turned, pushed, twisted and scaled within what each allows. Only where it fits and
  nothing stands. One drag is one undo step; `X` clears the mix's kinds away. Walls, people and items are not strewn.
- **Layers.** Walls, people, items and each category of object: hidden (not drawn, not clickable) or locked (drawn, left
  alone by click, box, line and eraser). A click on a name shows it alone. Lasts until the editor closes; nothing is saved.
- **Budget meter.** The status bar shows the things, lights and triangles of the square looked at against the limits of
  `square_check.gd` (what `studio godot maps` fails on): amber from 85 %, red over. The inspector says what one costs.
- **Reference image.** A PNG (say `docs/world/tower/plan.png`) drawn flat under the grid, with offset, tiles per pixel,
  opacity and lock. Editor only.
- **Zones.** `content/zones.toml`: inclusive rectangles, `safe`, on every level. Draw, drag edges, delete.
- **Grey pieces.** New blocking pieces for blocking out: `object.grey_room_wall`, `grey_doorway` (a wall that does not
  block), `grey_fence` (blocks walking, not shots), `grey_solid_2` and `grey_solid_4` (squares of that side). The
  existing `grey_wall_0..4` are yard scenery that blocks nothing.
- **Routes.** Drag a stop, click a leg to insert one, `Del` on a stop; a handle on the ring sets the wander radius.
- Editor settings that belong to the map (axis, reference image) are in `client/areas/editor.json`, by square.
- **Height** is per tile corner in 0.25 m steps, ground level only. The brush shows cliffs (over 4 steps) in red. A tile
  under a wall or large object is "pinned": flatten moves it as one, raise warns.
- **Stamps** are JSON in `client/areas/templates/`, the old format plus optional `npcs`, `items`, `ground`, `nudge`,
  `yaw`, `scale`. A stamp is a clip saved to a file.
- **Thumbnails** are rendered once per model in a `SubViewport`, a few a frame, cached in `user://editor_thumbs/`
  keyed by model and its modified time. Headless shows the name.

## Validation
The server's own rules, run on the document, so green here means it loads. Errors: everything `load_maps` refuses
(unknown key, off the ground, overlap, placed twice, too loose, uneven ground, wet slope, blocked spawn, person or
item, bad route, spawn count). Overlap and placed-twice count only entries that can exist together: the same `var` with
disjoint ranges never do (nor does a `cleared_by` thing with one that comes `from` 1 of its var). Also errors: an
unknown var or one the client is not told of, `from >= until`, a bound without `var`. Warnings, editor only: a ladder or stairs without its partner or with its arrival tile
blocked; a person or clickable object unreachable from the spawn or a level link in the loaded region; the CI smoke's
walk (3 east, 3 north of the spawn) blocked. Each has a square, level, tile and, if it has one, the entry.

Errors do not stop editing. **Save** with errors asks first ("the game will not start with this"). **Play** refuses and
jumps to the first one.

## Split of work
- **A (Rust core):** `shared/src/map.rs`, `zones.rs` and `map_edit/` (document, operations, undo, clips, mirror,
  writer, checks, recovery; no Godot), `client-ext/src/map_document.rs`, server reload.
- **B (shell and viewport):** `client/scripts/editor/` mode, camera, view, tools and gizmos, mirror, shapes, readouts,
  underlay, routes, zones on the map, hooks in `world_view.gd` and `map_view.gd`, the smoke.
- **C (palette and panels):** palette, thumbnails, inspector, stage list, problems, stamps, dialogs, grey pieces.
  B and C never parse or write map or zone TOML.

The API below is the contract. Changing it takes both.

## API: `MapDocument` (RefCounted)
Conventions: `tile: Vector2i` in world tiles, y north. `square: Vector3i` = (sx, sy, level), as `map_view.gd` keys.
`uid: int` names an entry for the life of the document, across undo; never saved. Whole-number floats are accepted
where an int is meant (JSON stamps).

An **Entry** dictionary: `{uid, kind: "object"|"npc"|"item", key, level, tile}`; objects add `rot`, `nudge: Vector2i`,
`yaw`, `scale`; NPCs add `wander`, `route: Array[Vector2i]`; both may add `var`, `from`, `until` (absent when unset; set
to `null` to clear). To create one, leave out `uid`; omitted fields default.

A **Delta** is what every edit returns: `{ok: bool, error: String, squares: [{square, added: [Entry],
removed: PackedInt64Array, ground: bool, heights: bool}], zones: bool, backup: String}`. A changed entry is in both `removed` and `added` under the
same uid. A failed edit changes nothing.

```
open(content_dir: String) -> bool                      # defs and every square
last_error() -> String
catalogue() -> Array        # {kind, key, name, category, model, width, length, wall, blocks_walk, size}
squares() -> Array[Vector3i]
square(square: Vector2i, level: int) -> Dictionary     # as ContentLibrary.square, plus uid per entry, and `items`
heights(square: Vector2i) -> PackedFloat32Array        # metres, south row first, as ContentLibrary.hills; [] if flat

pick(tile: Vector2i, level: int) -> PackedInt64Array   # by footprint and wall edge, topmost first
in_rect(rect: Rect2i, level: int, kinds: PackedStringArray) -> PackedInt64Array
entry(uid: int) -> Dictionary
footprint(key: String, tile: Vector2i, rot: int) -> Array[Vector2i]
ground_at(tile: Vector2i, level: int) -> String        # "d" "g" "c" "m" "w" or "."
corner_height(corner: Vector2i) -> int                 # steps
loose_limits(key: String) -> Dictionary                # {nudge, yaw, scale_min, scale_max}
check_place(entries: Array) -> Array                   # per entry "" or why not; for the red ghost
mirrored(entries: Array) -> Array                      # the twins under the current mirror, for ghosts

set_mirror(axes: int, axis2: Vector2i)                 # bits: 1 east-west, 2 north-south; 0 off

begin(label: String)        # edits until commit are one undo step (a brush stroke, a drag)
commit()
cancel() -> Dictionary      # Delta that takes the open step back
place(entries: Array) -> Dictionary
erase(uids: PackedInt64Array) -> Dictionary
move_by(uids: PackedInt64Array, by: Vector2i, level_by: int) -> Dictionary
rotate(uids: PackedInt64Array, turns: int, pivot2: Vector2i) -> Dictionary   # pivot doubled, like axis2
set_fields(uid: int, fields: Dictionary) -> Dictionary
paint_ground(tiles: Array[Vector2i], level: int, surface: String) -> Dictionary
fill_ground(tile: Vector2i, level: int, surface: String) -> Dictionary      # connected, within the loaded 3x3
paint_height(corners: Array[Vector2i], mode: String, amount: int) -> Dictionary  # "add" "set" "smooth"
wall_line(key: String, from: Vector2i, to: Vector2i, level: int) -> Dictionary  # tile corners, axis-aligned
wall_room(key: String, rect: Rect2i, level: int) -> Dictionary
set_spawn(tile: Vector2i) -> Dictionary
create_square(square: Vector2i, level: int) -> Dictionary

copy(uids: PackedInt64Array, rect: Rect2i, level: int, with_ground: bool) -> Dictionary   # Clip
clip_entries(clip: Dictionary, at: Vector2i, level: int, turns: int) -> Array              # for the ghost
stamp(clip: Dictionary, at: Vector2i, level: int, turns: int) -> Dictionary                # Delta

undo() -> Dictionary        # Delta
redo() -> Dictionary
undo_label() -> String      # "" when there is nothing
redo_label() -> String

problems() -> Array         # {severity: "error"|"warning", code, message, square, tile, uid (0 none)}
dirty() -> Array[Vector3i]  # differs from disk; undoing back clears it
zones_dirty() -> bool       # the same for zones.toml
discard_changes() -> Dictionary   # Delta; everything back to disk after keeping a copy; clears undo
changed_on_disk() -> Array[Vector3i]
reload_from_disk(squares: Array[Vector3i]) -> Dictionary   # Delta; clears undo
save(force: bool) -> Dictionary   # force: despite errors. {ok, written: PackedStringArray, error, problems, conflicts}
save_over() -> Dictionary         # overwrite conflicting files, after backing them up; adds `backup`

vars() -> PackedStringArray       # var keys, for the condition fields
reflect(uids: PackedInt64Array) -> Dictionary                  # copies across the current mirror axes
twins(uids: PackedInt64Array) -> PackedInt64Array
replace_key(from: String, to: String, uids: PackedInt64Array) -> Dictionary   # empty uids: everywhere
create_region(squares: Rect2i, level: int, surface: String) -> Dictionary     # in square coordinates, one step
zones() -> Array                  # {kind, rect: Rect2i}
set_zone(index: int, zone: Dictionary) -> Dictionary           # -1 adds; {} removes
set_recovery_dir(path: String)
recovery() -> Dictionary          # {} or {when, squares, stale: bool}
recover() -> Dictionary           # Delta
discard_recovery()
```

A Clip: `{name, size: [w, h], objects: [{key, dx, dy, rot, ...}], npcs, items, ground: [rows]}`, relative to the
south-west corner.

**Server.** B sends `conn.say("::reload maps")` after a save and waits (5 s) for the message `Maps reloaded.` or
`Maps not reloaded: <first problem>`. A defines both strings. The reload rereads `zones.toml` too.

**Stub for B.** `editor/fake_document.gd`: `square`, `catalogue`, `place`, `erase`, `pick`, `paint_ground`, `undo` over
dictionaries read from `ContentLibrary`. Deleted when the real class passes the smoke.

## Inside the document (A)
- State: `MapSquare`s in their file order with a uid per entry, each file's leading comment lines, and the text as read.
  New entries are appended; a removed one returns to its index on undo. Order is preserved, never sorted (most files
  are not in any sorted order).
- One primitive change type with an exact inverse (insert, remove, replace entry; set tiles; set corners; spawn; create
  square). A step is a labelled list of them. Nothing else mutates the document.
- **Writer:** canonical form of today's files: comments, `version`, `square`, `spawn`, `[ground]`, `[heights]`,
  objects, NPCs, items; defaults omitted; LF. It destructures every struct without `..`, so a new map field (the tower
  plan adds some) fails to compile until written. A square equal to what was read is not rewritten at all. On open, a
  file the writer would not reproduce is flagged: saving it would drop hand comments or layout.
- Save writes a temporary file and renames it, only for dirty squares, after comparing the disk text with what was read.
- **Zones** are part of the document: each `[[zone]]` keeps the comment lines above it, the file keeps its header, and
  undo, dirty, save and conflicts cover it. Saved only if changed.
- **Recovery** (`journal.rs`). After each committed step, undo or redo, the dirty files (as they would be saved, plus
  the hash of what was read) are written to `journal-<hash of the content folder>/` in the recovery folder
  (`user://editor_recovery/`): files named for their contents, then a manifest naming and hashing them, so a damaged or
  half-written journal reads as none. Nothing dirty clears it. An open stroke is not journaled until committed. A write
  that fails is logged and never fails the edit.
  - A journal found on opening is left alone until answered. B offers it: `recover` or `discard_recovery`. If an edit
    is made first, it is moved to `unanswered-<time>/`, where it can still be recovered this session (after a restart,
    by hand).
  - `recover` puts its files into the document, dirty, backing up unsaved work on the same files and clearing undo.
    `stale` means disk has moved on; saving those files then conflicts, as after any outside change.
  - Before `save_over` the disk versions, and before `reload_from_disk` or `recover` the document's, are copied to the
    recovery folder under a timestamp and reported as `backup`. Clearing the journal leaves them.
- `var`, `from`, `until` are new optional fields of `Placement` and `NpcSpawn`, written after the existing ones; the
  loader and the writer learn them together.
- **Checks:** split `load_maps` into "build collision and report structured problems for these squares", used by both.
  `load_maps` keeps its behaviour and messages. The document rechecks only touched squares and their neighbours, with
  ground from two squares out, plus a cached global spawn count.

## Server reload
`::reload maps` is a dev-server command the tick runner answers itself. It runs `load_maps` on the whole content folder
(the rules are global), and on failure changes nothing. On success `World::apply_maps` diffs old against new:
- collision, rails, stops, counters and the fingerprint are replaced;
- unchanged objects and NPCs keep their state (position, health, depletion, timers);
- removed ones end the work, fights, talk and timers aimed at them, and leave view; added ones spawn;
- a player, NPC or lying item now on a blocked tile moves to the nearest free one;
- rides are ended if rails or stops changed; the recorder loses track, as on a script reload.

Content definitions and `ids.lock` are not reread: a new key still needs a restart. This is the risky step: tests first.

## Drawing edits
`map_view.gd` builds a square over many frames and never changes it. The editor does not rebuild squares.
`editor/edit_view.gd` extends it, reads squares from the document, and `apply(delta)` patches:

| Change | Work |
|---|---|
| Object added, removed, moved | its holder by uid; a batched kind rebuilds only that key's `MultiMesh` |
| Ground paint | that square's weight texture, and its land mesh if a tile gained or lost ground |
| Water touched | the water of that square, and of a neighbour within 3 tiles; at most every 100 ms in a stroke |
| Height | the land mesh of squares sharing the corners; re-lift the things on changed tiles |
| New square | the normal build |

Top-down and with the blocked overlay, each wall's edge is marked: a whole strip for a solid one, its ends for a
doorway, dashes for a fence or rail.

`TileSpace.heights` is updated per square from `heights()`. Pointer picking (`editor/shapes.gd`,
`edit_view.under_rays`): blocks of 8 tiles by their boxes, then each thing's box, then the triangles of its meshes, nearest
first; after that what a ray 5 pixels off meets, then `pick(tile)`. Glows are not clickable. The hover outline and its name
come from the same list as the click. Leaving the editor reloads the game's `ContentLibrary` squares and collision and rebuilds what
changed (minimap and world map too).

## Budget (mid-range machine, release or dev profile)
| What | Limit |
|---|---|
| Editor frame, 3 x 3 squares shown | 60 fps |
| Place, erase, move 1 thing: edit plus redraw | 4 ms |
| Brush stroke, per frame | 8 ms |
| Move 500 selected | 50 ms once on release; the ghost follows at frame rate |
| `problems()` after an edit (called 250 ms after the last) | 30 ms |
| `open` / `save` / server reload | 2 s / 200 ms / 1 s |

Measured 2026-12-22 on the fullest square near the spawn (522 things, dev profile, nothing else running): place 4 ms, move 500
43 ms, problems 21 ms. The editor smoke prints them (`editor budget:`); measure with no build running beside it.

A builds a timing test for the document rows; B logs `apply` times as `[hitch]` does. A miss is measured first; then
validation or open moves to a thread.

## Tests
**Rust (A):**
- Round trip: every file in `content/maps/` parses and writes back byte-identically.
- Property (`proptest`): random edit sequences, then undo all = original bytes; redo all = the edited document; save and
  reopen = the document. Mirroring a clip twice is identity; a mirrored footprint is the reflected tile set.
- Cases: condition overlaps; zone comments survive; recovery restores; backups exist; each operation's Delta; walls on shared edges; moves across squares and levels; clips; stale-file refusal.
- Checks: the document's `problems()` errors equal `load_maps`' on the same broken content.
- Server: `apply_maps` keeps untouched state, handles each removal, unsticks a player; same seed, same result.

**Godot smoke (B),** `--quit-after-editor-smoke`, on a temporary copy of `content/` via `--content=`: enter the editor;
place, box-move, mirror a wall room, paint ground and height, add an NPC; check node counts and footprints after each;
set a stage condition and switch Stage; draw a zone; undo all and compare `dirty()` empty; redo, save, reload, `F5`, assert the player's tile and that the new NPC is in
view; leave. Fails on any script error. Added to `studio check --godot`.

**By eye (user):** the pass test is building one mirrored tower wing and one market corner without opening a file.
