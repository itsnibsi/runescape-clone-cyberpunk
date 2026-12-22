# Data editor

Items, people, objects, recipes, shops, quests and abilities, edited in the game (developer builds only). It writes the
same `content/data/**/*.toml` files that are edited by hand, and either way stays open.

`F6` opens it, on whatever is under the pointer, in the game or the map editor; `F6` or `Esc` goes back.

## Keys
| Keys | Does |
|---|---|
| `F6` / `Esc` | open on what is under the pointer / close |
| `F5` | save, and be in the game where it can be tried: the item in your bag, beside the person or thing, a recipe's ingredients at its station, a quest at its start beside whoever gives it |
| `Ctrl+S` | save, and have the running game take it up |
| `Ctrl+Z` / `Ctrl+Y` | undo / redo; typing in one field is one step |
| `Ctrl+N` / `Ctrl+D` / `F2` | new / duplicate / rename everywhere |
| `Ctrl+E` | its fields / its script |
| `Ctrl+F` / `Ctrl+P` | search this kind / go to anything by name |
| `Alt+Left` / `Alt+Right` | back / forward through what was shown |

## The window
- Left: the kind's definitions by file. Middle: a form made from `content/schemas/data.schema.json`. Right: the model
  and icon, then **Used by** (definitions, maps and scripts, with lines) and **Problems**.
- A field that is not written is dim and shows what the game takes instead. Sections not in use are `+ name` buttons.
- A field that names another thing opens a picker with pictures; the arrow beside it goes there.
- "Recipe for it", "Sell it in", "Give it a shop" and "Place on the map" make the next thing already filled in.
- A new item's icon is drawn from its model when it is saved, and drawn again when the model changes.

## Scripts
**Script** shows the server scripts that name the thing (a quest's by its var), in place of the form. Typing in quotes
offers the content's keys, elsewhere the functions of the script API. "Quest from them" on a person makes a quest with a
script that already plays: offered, wants something, takes it, ends; only the lines marked TODO are left to write.
Scripts are saved with the data and by the same rules: undo, recovery, never over a file changed on disk. The server
decides whether they load. If one does not, the files are written, the game stays as it was, and the line is shown.

## Taking it up without a restart
After a save the client sends `::reload data`. The server rereads definitions, maps and scripts and takes all of them or
none (`World::apply_content`); then the client reads its library again and redraws what changed. What characters are
saved by cannot change under a running game: the skills, the containers, an item or var that is gone, or an item that
stacks or is worn differently. The answer says which, and that one needs a restart.

## Rules
- **A file keeps its comments, its order and its layout.** Only the fields that change are rewritten, laid out as
  `taplo` would. Tests set every field of every shipped file to itself, and take out and put back an element of every
  shipped list, and compare the text byte for byte.
- **Nothing broken is saved.** Saving runs the server's own loader over all of the content first. What is wrong is said
  with its file, line and key.
- **Nothing is overwritten.** A file that changed on disk since it was read stops the save; the author takes the disk's
  version of it or cancels. Files not edited here are simply read again.
- **Nothing is lost.** Undo has no limit within a session, and each edit is also in a journal under
  `user://data_recovery/`, offered at the next start after a crash.
- **Ids are not the author's business.** Saving gives new keys their numbers in `ids.lock`, keeps the number of a
  renamed one, puts away that of a deleted one, and rewrites the script typings.
- **Renaming renames everywhere**: definitions, maps, scripts (and `Stage.<quest>`), as one step.

## Code
`shared/src/data_edit/`: `mod.rs` (the document and its steps), `toml_ops.rs` (changes in place), `store.rs` (saving),
`uses.rs`; undo, journal and saving are `shared/src/edited/`. `client-ext/src/data_document.rs` converts values for GDScript.
The window is `client/scripts/editor/data/`: `data_editor.gd`, `data_form.gd` (the form), `data_schema.gd`, `picker.gd`,
`data_dialogs.gd` (new, rename, delete; saving, conflicts and recovery are `../panels/document_dialogs.gd`, shared with the interface editor), `icon_maker.gd`, and `data_smoke.gd`, its part of
`studio godot editor`. The words in the schema that make pickers (`x-names` and others) are in `content.md`.
