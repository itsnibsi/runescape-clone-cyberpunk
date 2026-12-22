# The in-game map editor (client side)

Spec: `docs/design/map-editor.md`. The document API (`MapDocument`) is the contract there; `fake_document.gd` stands in
for it until the Rust class is real, and GDScript never reads or writes map TOML.

## Who owns what
- **Shell and viewport:** everything in this folder except `panels/`.
- **Panels:** `panels/` (palette, thumbnails, stamps, inspector).

## The interface between them
The shell makes one `EditorState` (`editor_state.gd`) and, for each panel script that exists, does `new()`, puts it in
its dock and calls `setup(state)`. A missing script gets a plain stand-in (`fallback_panels.gd`), so either side runs
without the other.

| Script | Dock | Must have |
|---|---|---|
| `panels/palette_panel.gd` | left | `setup(state)`, `focus_search()` (the `/` key) |
| `panels/stamps_panel.gd` (optional) | left, under the palette | `setup(state)` |
| `panels/inspector_panel.gd` | right, over Problems | `setup(state)` |

Each extends `Control`. The shell gives the docks their width (palette 264, inspector 252) and the theme
(`UiTheme.theme()`, inherited); a panel fills its dock and scrolls its own content.

### `EditorState`, what a panel may use
```
var doc: Object               # the MapDocument (or the fake): read freely, edit only through edit()/apply()
var library: RefCounted       # the game's ContentLibrary, for models and names
var content_dir: String
var tool: String              # "select" "place" "wall" "ground" "height" "people"
var level: int
var brush: Dictionary         # what the next click places; {} for nothing
var selection: PackedInt64Array

signal brush_changed(brush: Dictionary)
signal selection_changed(uids: PackedInt64Array)
signal document_changed(delta: Dictionary)   # after every edit, undo and redo
signal tool_changed(tool: String)
signal level_changed(level: int)
signal stamp_requested                        # Ctrl+G: the palette/stamps panel asks a name and saves selection_clip()

func set_brush(brush: Dictionary) -> void     # the shell switches to the fitting tool
func set_selection(uids: PackedInt64Array) -> void
func edit(label: String, work: Callable) -> bool   # `work` returns a Delta; one undo step; redraws; reports errors
func apply(delta: Dictionary) -> bool         # for a Delta already made (inside begin/commit of your own)
func selection_clip(name: String) -> Dictionary    # doc.copy() of the selection, {} if nothing is selected
func say(text: String, bad := false) -> void  # the status bar
func fly_to(tile: Vector2i, level: int) -> void
```
Brushes: `{type: "entry", kind: "object"|"npc"|"item", key, rot}` (plus optional `nudge`, `yaw`, `scale`, `wander`), or
`{type: "clip", clip: Clip}` for a stamp. A palette shows the current brush as selected on `brush_changed` (the shell
also sets brushes: pick-up with `Alt`+click, the hotbar, paste).

Keys: the shell takes single-letter keys only while no `LineEdit`, `TextEdit` or `SpinBox` has focus. A panel's search
box gives focus back (`release_focus()`) on `Enter` and `Esc`.
