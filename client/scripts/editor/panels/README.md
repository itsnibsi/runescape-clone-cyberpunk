# Editor panels

Each takes the shell's `EditorState` (`../README.md`) through `setup(state)` and edits only through it.

| Script | What | Beyond `setup(state)` |
|---|---|---|
| `palette_panel.gd` | objects, people, items; thumbnails, favourites, recents | `focus_search()` |
| `stamps_panel.gd` | save the selection, place, mirror, rename, delete | answers `state.stamp_requested` |
| `inspector_panel.gd` | every field of the selection, "appears when", swap, replace all | |
| `problems_panel.gd` | the problems list | `first_error()`, `jump(problem)` for `F5`; `refresh()` |
| `maps_panel.gd` | levels, square overview, new region | |
| `stage_list.gd` | toolbar control | signal `stage_changed(var, value)`; `shows(entry, var, value)` for ghosting |
| `dialogs.gd` | save, unsaved guard, disk conflict, recovery, replace all, new region | see below |

## What the shell has to do
- **Dialogs:** `const Dialogs := preload("res://scripts/editor/panels/dialogs.gd")`, then
  `Dialogs.for_state(state, self)`. `save(then)` for `Ctrl+S` and `F5`, `guard(then)` for leaving the editor,
  `new_region()` for File > New region. Connect `saved(written)` to send `::reload maps`. Closing the window already
  asks. `set_recovery_dir` and the recovery offer happen on first use (the palette's `setup`).
- **Keys:** leave them alone while `modal.gd`'s `is_open()` is true.
- **Stage:** a brush may carry `var` and `from` (also each entry of a clip brush): put them on what you place.
  `staged` is the list's own mark; drop it.
- **Swap and replace** call `doc.erase` then `doc.place` inside one `state.edit`, and return the two Deltas'
  `squares` joined.

## Testing alone
`preview/smoke.gd` (headless, drives every panel over `preview/stand_in_doc.gd`; run it with `godot --headless --path
client -s res://scripts/editor/panels/preview/smoke.gd`) and `preview/preview.tscn` (to look; `-- --shot=<png>
--scene=one|many|npc|stage|grey|conflict|errors|guard|replace|region|recover`).
