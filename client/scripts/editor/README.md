# The in-game map editor (client side)

Spec: `docs/design/map-editor.md`. `F4` in the world opens it (developer builds only). The document API
(`MapDocument`, Rust) is the contract in the spec; GDScript never reads or writes map TOML. Conditions
("appears when") are kept and shown here; the game applies them for each player (`docs/design/maps.md`).

## What is where
| File | What |
|---|---|
| `editor_mode.gd` | the mode: entering and leaving, input and keys, mirror, overlays, save and play |
| `shell.gd`, `ui_kit.gd` | menus, toolbar, options strip, docks, status bar |
| `editor_state.gd` | what the shell, tools and panels share (below) |
| `edit_view.gd` | `map_view.gd` over the document, redrawn a Delta at a time |
| `editor_camera.gd`, `gizmos.gd`, `grid_math.gd` | camera; drawn lines, outlines and ghosts; tile geometry |
| `grid_lines.gd`, `wall_lines.gd` | the grid, in chunks; the strips that mark walls from above |
| `people.gd` | people drawn as in the game, painted and dressed |
| `layers.gd`, `load_meter.gd` | what is hidden or locked; what the square costs against its limits |
| `tools/` | one script per tool, each extending `tools/tool.gd` |
| `underlay.gd` | the reference image; kept with the mirror axis per square in `client/areas/editor.json` |
| `panels/` | palette, stamps, command palette, layers, inspector, problems, map, stage list, dialogs (`panels/README.md`) |
| `editor_smoke.gd` | headless check of the whole editor |

## `EditorState`
```
var doc: Object               # the MapDocument: read freely, edit only through edit()/apply()
var library: RefCounted       # the game's ContentLibrary
var content_dir: String
var tool: String              # "select" "place" "wall" "ground" "height" "people" "zone" "measure" "scatter"
var level: int
var brush: Dictionary         # what the next click places; {} for nothing
var selection: PackedInt64Array
var stage: Dictionary         # {var, value} to ghost what is not there then; {} shows everything

var layers                    # hidden and locked kinds (`layers.gd`); ask `mode.touchable(uids)` before a click or erase

signal brush_changed(brush: Dictionary)
signal selection_changed(uids: PackedInt64Array)
signal document_changed(delta: Dictionary)   # after every edit, undo and redo
signal tool_changed(tool: String)
signal level_changed(level: int)
signal stage_changed(stage: Dictionary)
signal stamp_requested                        # Ctrl+G

func set_brush(brush: Dictionary) -> void     # the shell switches to the fitting tool
func set_selection(uids: PackedInt64Array) -> void
func edit(label: String, work: Callable) -> bool   # `work` returns a Delta; one undo step; redraws; reports errors
func apply(delta: Dictionary) -> bool         # for a Delta already made
func selection_clip(name: String) -> Dictionary    # doc.copy() of the selection, {} if nothing is selected
func say(text: String, bad := false) -> void  # the status bar
func fly_to(tile: Vector2i, level: int, uid := 0) -> void
```
Brushes: `{type: "entry", kind: "object"|"npc"|"item", key, rot}` plus optional `nudge`, `yaw`, `scale`, `wander`,
`var`, `from`, `until`; or `{type: "clip", clip: Clip}` for a stamp.

## Keys
Listed in the spec. The shell takes none while a text field has focus or a dialog is up. A new key goes in
`editor_mode.gd` (`key_pressed`), or in the tool's `key()` if it only means something there.

## Checking
`godot --headless --path client -- --quit-after-editor-smoke --server=<server> --editor-settings=<file>
--editor-lists=<file> --editor-stamps=<folder> --editor-recovery=<folder>` prints `EDITOR_OK`. Add `--content=<a copy of content/>` to check
saving and playing. With a
window, `--editor-shots=<folder>` writes screenshots and the palette's pictures are checked. The `editor budget:`
lines say what edits cost (printed, not judged). The panels alone: `panels/preview/smoke.gd`.

`shapes.gd` is what the pointer's ray meets of a drawn thing; `editor_mode.all_at(screen)` lists all of them, nearest first.
