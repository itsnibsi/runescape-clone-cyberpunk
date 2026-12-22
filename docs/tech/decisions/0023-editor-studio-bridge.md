# 0023: The Godot editor talks to `studio` through a child process and one JSON document

Status: accepted 2026-12-14. Part of Milestone 3.

## Decision
- The Jig editor plugin (`client/addons/jig/`) runs `studio` as a child process (`OS.execute_with_pipe`, two reader
  threads) and reads **one JSON document from stdout**: `studio check --json`, `studio doctor --json`. Exit codes do not matter to
  the editor; `ok` in the document does. The editor ignores fields it does not know, so the CLI can add fields without a plugin change.
- It starts `studio` through `cargo run --manifest-path <repo>/Cargo.toml -q -p studio -- --root <repo> ...`. `--root` exists because
  the editor cannot set a child's working directory.
- Content counts are a structured `counts` object in `content-check --json` (passed through on its step by `check --json`), not
  parsed from the `OK: 35 item, ...` sentence.
- `studio play [--godot <exe>]` builds, then starts the game the way F5 does; the editor passes its own executable.
- The parsing is plain GDScript in `diagnostics_model.gd`, tested headless against committed output (`studio godot jig`).

## Why
- A child process keeps the editor thread free and needs nothing built into the editor; a GDExtension call would block it or need
  its own threading, and would tie the plugin to the client extension build.
- `cargo run` is slower to start (about half a second when up to date) but cannot run a `studio` older than the source.
- Output as one document, with unknown fields ignored, is the contract later tabs (Quest Lab, Trace Deck) can extend.

## Consequences
- The editor needs `cargo` on its PATH. A missing one is shown in the panel, not a crash.
- Windows opens `.toml` and `.luau` through `cmd /c code --goto file:line` (setting `jig/external_editor`, empty means the OS default).
- No `export_presets.cfg` exists yet. When one does, exclude `addons/jig/*` and `scripts/editor/*` from it: until then the in-game editors are shut out of a
  release only by `OS.is_debug_build()`.
