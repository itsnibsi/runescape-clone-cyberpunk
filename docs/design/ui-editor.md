# Interface editor

The windows made from `content/ui`, and the look of all of them, edited in the game (developer builds only). It writes the same
files that are edited by hand (`ui-format.md`), and either way stays open.

`F7` opens it on the window under the pointer; `F7` or `Esc` goes back.

## Keys
| Keys | Does |
|---|---|
| `F5` | save, and be back in the game with it |
| `Ctrl+S` | save, and have the running game take it up |
| `Ctrl+Z` / `Ctrl+Y` | undo / redo; a colour dragged over many values is one step |
| `Ctrl+N` | a new window, in a file of its own |
| `Ctrl+T` | **Try it**: clicks work the window, and what it would send is said at the bottom; nothing is sent |
| `Ctrl+D` / `F2` / `Delete` | duplicate / rename / delete the part |
| `Up` / `Down` | the part above / below in the tree |
| `Alt+Up` / `Alt+Down` | move the part among those beside it |

## The screen
- **Left**: the tree of parts, and the parts that can be added: click one, or drag it to its place. Drag in the tree or on the window
  to move a part; a line shows where it lands. A window has rows and columns and no free positions, so a part always lands beside or in another.
- **Middle**: the real window (`BuiltWindow`) with sample things in it, close up or as large as it is on a screen of 1280 x 720, 1600 x 900 or
  1920 x 1080. A click selects. While something is wrong it shows the last good version and says so.
- **Right**: a form made from `content/schemas/ui.schema.json`. What is not written is dim and shows what the game takes instead. What is
  wrong stands beside its field. Setting a key takes out the one it cannot stand beside (`do` and `intent`, `icon` and `text`).
- `*` marks a part the game's code asks for by name (`BuiltWindow.needs`): it moves and changes, but cannot be renamed or deleted.
- **The look**: colours, spaces and type, with a window of each kind following. Frames and styles are edited in `content/ui/base.toml`.
  The frames and buttons are painted pictures: after changing one of their colours, run `make_ui_textures.gd` (the editor says for which).

A new window is only a file: code has to open it and fill it.

## Rules
Those of the data editor (`data-editor.md` > Rules): comments, order and layout stay, nothing broken is saved, a file changed on disk is
not written over, and every edit is in a journal (`user://ui_recovery/`) until it is saved. Closing the editor keeps unsaved edits
for the next `F7`; the game goes on with what is on disk.

## Code
`shared/src/ui/edit.rs` changes the text; `shared/src/edited/` holds undo, journal and saving, shared with the data editor;
`client-ext/src/ui_document.rs` is the binding. The screen is `client/scripts/editor/ui/`: `ui_editor.gd`, `ui_tree.gd`, `ui_stage.gd` (the
preview), `ui_fields.gd` (lets the data editor's form edit a part), `ui_look_list.gd`, `ui_sheet.gd` (the windows that follow the look, from the
gallery's `cells.gd`), `ui_dialogs.gd`. `ui_smoke.gd` is its part of `studio godot editor`; `--editor-only=interface` after that runs it alone (12 s).
