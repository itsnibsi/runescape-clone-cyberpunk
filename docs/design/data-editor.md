# Data editor

Items, people, objects, recipes, shops, quests and abilities, edited in the game (developer builds only). It writes the
same `content/data/**/*.toml` files that are edited by hand, and either way stays open.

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
`recovery.rs`, `uses.rs`. `client-ext/src/data_document.rs` converts values for GDScript.
