# 0009 The client builds the world from map data

Status: accepted (2026-12-07). Replaces "the client renders the scene itself" in 0008.

## Decisions
- **Server and client read the same square files** through `shared::map`; GDScript reaches them via `ContentLibrary`. As in
  RuneScape, the map is client-side data rather than something sent over the game connection.
- **A fingerprint at login** (FNV-1a over map files and object definitions, protocol 3) catches mismatched copies. It is
  not a security measure: the server is authoritative whatever the client draws.
- **Object definitions are the piece catalogue** (`model`, `category`); one generic map node shows any of them, so a new
  piece needs no script or wrapper scene. Scenery is an object without name and examine.
- **The editor is Godot plus our palette.** Any other tool that writes square files would also work.
- **No draw batching yet.** Measure with a real town first.
