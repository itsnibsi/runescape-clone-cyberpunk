# 0008 Maps: authored as nodes, exported as placements

Status: accepted (2026-12-07)

## Decisions
- **Areas are ordinary nodes** (ground rectangles, piece instances), not `GridMap` cells: readable in the file, editable
  without a painting tool, and able to put walls on tile edges.
- **The exporter records placements only.** Collision is derived in `shared::map` from the definitions, so it is tested
  Rust and a definition change needs no re-export.
- **The export is committed** and CI re-exports to compare. The server never reads scenes.
- **The client renders the scene itself**, not the export.
- **North is -z in Godot** (`client/scripts/tile_space.gd`); `+z` drew the world mirrored.
