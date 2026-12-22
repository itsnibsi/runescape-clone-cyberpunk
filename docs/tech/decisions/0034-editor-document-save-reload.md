# 0034: The map editor edits a document, saves files and asks the server to reload

Status: accepted 2026-12-22 (the spec `docs/design/map-editor.md`). Replaces the edit-intent plan of
`docs/plans/2026-12-21-editor-1-spine.md` steps 3 to 7.

## Decision
The editor keeps an in-memory **document** of every map square (`shared::map_edit`, bound to Godot as `MapDocument`).
Every change is a small reversible operation on it. Saving writes the changed `content/maps/*.toml`; the client then
sends `::reload maps`, and the server loads the folder as at start and applies the difference to the running world.

- **No per-edit protocol.** Edits never cross the network, so there is no second, half-trusted copy of the map rules
  inside the server and `PROTOCOL_VERSION` does not move. The cost: a change is playable only after a save.
- **One set of rules.** The document and `load_maps` share the same checks, so a map the editor calls good loads.
- **Rust owns the files.** GDScript never parses or writes map TOML. The writer is canonical and takes every struct
  apart without `..`, so a new map field does not compile until it is written.
- **Editing a remote server is not possible** this way, and is not wanted (single-player first).
