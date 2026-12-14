# Bloombench 0c: Godot `EditorPlugin` shell and diagnostics dock

Status: **proposed 2026-12-14, waiting for approval.** Part of [m3-bloombench.md](m3-bloombench.md) (Priority 0 — Critical). Depends on `2026-12-14-studio-cli-and-schemas.md`.
Goal: create the Bloombench Godot editor integration shell backed by `tools/studio` so every Phase 2–5 tool (Content Explorer, Quest Lab, UI Atlas, Worldsmith, Trace Deck) mounts into one cohesive studio workbench.

## Scope
- **Plugin layout (`client/addons/bloombench/`):**
  - Register an `EditorPlugin` enabled alongside `client/addons/map_export/` (without breaking or duplicating `map_export`'s scene exporter or palette).
  - Add one main **Bloombench** bottom/main dock with a clean tab/module switcher (`Overview`, `Content`, `Quests`, `UI`, `World`, `Trace`) so tools appear as tabs are built rather than crowding Godot with six separate docks.
- **Rust CLI bridge:**
  - Run `studio` subcommands asynchronously from the editor (`check --json`, `doctor --json`, `test`) and cache the latest results without freezing the Godot editor thread.
  - Record the editor ↔ `studio` JSON IPC contract in `docs/tech/decisions/`.
- **Overview & clickable diagnostics:**
  - Show live project health on the Overview tab: content/quest/test counts, `doctor` status, and recent check results.
  - Display `RB-*` diagnostics in a filterable list; clicking a diagnostic opens the offending `.toml`, `.luau`, or `.tscn` file in the configured editor (or Godot script/scene editor) at the reported line/key.
  - Add one-click **Run Checks**, **Reload Scripts**, and **Playtest** actions using `studio`.

## Explicitly out of scope
- Content browsing, quest graphing, world editing, or simulation UI (each arrives in its own plan).
- Shipping `addons/bloombench` or dev endpoints in release exports.

## Tests and checking
- Godot headless script compile check (`studio godot scripts`) and editor plugin load smoke test verifying `bloombench` enables cleanly with zero script/parse errors.
- Automated test verifying diagnostic JSON produced by `studio check --json` parses into clickable items in the plugin's GDScript model.
