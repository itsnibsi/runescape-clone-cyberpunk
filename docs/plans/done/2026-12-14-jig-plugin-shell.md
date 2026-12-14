# Jig 0c: Godot `EditorPlugin` shell and diagnostics dock

Status: **done 2026-12-14 (ADR 0023). The Overview tab's layout (busy left column, mostly empty list on a clean run) is to be revisited once more tabs and content exist; the options were a headline row plus chips, or diagnostics on their own tab.** Dock position and the Reload button settled. Part of [m3-jig.md](../m3-jig.md) item 3 (Priority 0). Builds on `2026-12-14-studio-cli-and-schemas.md` (`studio check --json`, ADR 0021/0022).
Goal: one Jig dock inside the Godot editor, backed by `studio`, that later tools mount into as tabs. This plan ships the shell and the Overview tab only.

## What exists today (the draft assumed more)
- `studio check --json` prints `{ok, steps:[{name, status ok|fail|skip, output[], diagnostics?}]}`. Only the `content-check` step has `diagnostics` (`RB-CONTENT-nnn`, category, file, key, line, message, action). `fmt`, `clippy`, `test` give output lines only.
- `studio doctor` has no `--json`; there is no `studio test` and no playtest subcommand.
- `client/addons/map_export` is the only plugin and is enabled in `project.godot`. `::reload` is a chat command; a `--dev` server also rereads edited scripts within a second.

## Scope
1. **Plugin `client/addons/jig/`** (`plugin.cfg`, `plugin.gd`, `@tool`), enabled next to `map_export` in `project.godot`; `map_export` is not touched. One dock, added with `add_control_to_dock`, holding a tab container. Overview is the only tab; other plans register theirs through one `add_tab(name, control)` call, so no tab appears before its tool exists.
2. **`studio` bridge** (`bridge.gd`): runs `studio` with `OS.execute_with_pipe`, reads output off the editor thread, emits a signal when done, keeps the last result per command. The editor never blocks; buttons show a running state at once and are disabled while their command runs. Binary: `target/debug/studio[.exe]` if present, else `cargo run -q -p studio --`.
3. **CLI additions** (small): `content-check --json` gains `counts` (`{item: 35, npc: 27, ...}`); in `tools/studio`: `doctor --json` (`{ok, tools:[{name, pinned, found, status}]}`) and a `studio play` that starts the game the way F5 does. Both get tests in the crate. No `studio test`: the Overview counts come from the `counts` object. Also `studio --root <dir>` (the editor cannot set a working directory) and `play --godot <exe>`.
4. **Overview tab:** step list with status from the last `check --json`; `doctor` status; content counts read from a new `counts` object in `content-check --json` (today they exist only inside the text line `OK: 35 item, 27 npc, ...`; the editor must not parse prose), passed through by `check --json`; **Run Checks**, **Playtest** buttons.
5. **Diagnostics list:** model (`diagnostics_model.gd`) turns the JSON into rows (code, category, file, line, message, action), filterable by category and text. Double click opens the file: `.tscn` through `EditorInterface.open_scene_from_path`, `.gd` in Godot's script editor at the line, `.toml` and `.luau` in the editor set in `EditorSettings` `jig/external_editor` (default: `code --goto file:line`), else the OS default.
6. **ADR `docs/tech/decisions/0023-editor-studio-bridge.md`:** the contract (one JSON document on stdout, exit code unchanged, the editor treats unknown fields as ignorable) and why a child process rather than a GDExtension call.

## Decided 2026-12-14
- No Reload Scripts button for now (returns with Trace Deck's command registry). Dock sits in the **bottom panel**.

## Out of scope
Content browsing, quest graphs, world editing, simulation UI (each has its plan). Shipping `addons/jig` in release exports: no `export_presets.cfg` exists yet, so there is nothing to exclude from; noted in ADR 0023 for when one does.

## Tests and checking
- Tests first: GDScript model test over a committed fixture of `check --json` (with and without diagnostics, `skip` steps, malformed JSON), run headless by `studio godot jig` (also in CI).
- `studio godot plugin` (local; needs `cargo`) also enables the plugin in a headless editor and fails on any script or parse error; `studio godot scripts` stays green.
- Rust tests for `doctor --json` and `play`; `studio check` and `studio godot scripts` pass.
- By hand in the editor (you run it, per the F5 rule): Run Checks does not stall the editor, a deliberate broken TOML shows a row, and double click lands on the line.
