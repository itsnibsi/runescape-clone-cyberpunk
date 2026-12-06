# Plan: Workspace scaffold (M1 step 1)

Status: **awaiting approval**

## Goal
A building, tested, CI-checked empty skeleton that proves the three riskiest toolchain pieces work on this
machine before any game code: (1) a Rust GDExtension loads in Godot 4.7.2, (2) `mlua` + vendored Luau compiles and
runs a sandboxed script, (3) `sqlx` SQLite opens and migrates. No gameplay.

## Approach
1. **Cargo workspace** (`resolver = "3"`, edition 2024): members `shared`, `server`, `client-ext`,
   `tools/content-check`, `tools/icon-render` (stub only). Shared `[workspace.dependencies]` pins.
2. **Versions** (re-verified by `cargo search` on 2026-12-06): godot(gdext) 0.5.6, mlua 0.12.3 (`luau`),
   sqlx 0.9.1, tokio 1.54.1, tracing 0.1.44, postcard 1.x (2.0 is only an RC). Godot 4.7.2 at
   `D:\Tools\Godot-4.7.2` (not committed). Recorded in `docs/tech/versions.md`.
   Before use, read the changelogs/feature lists for gdext API-version feature, mlua 0.12 `luau`/sandbox, sqlx 0.9
   SQLite + migrate.
3. **`shared`**: `branding.rs` (`DISPLAY_NAME`), `constants.rs` (`TICK_MS = 600`, `TILE_SIZE`, planes, map
   square/chunk sizes). Unit tests for constants relationships.
4. **`server`**: binary that starts, logs via `tracing`, exits. Spike test: open in-memory SQLite, run one
   migration.
5. **`client-ext`**: `cdylib` exposing one trivial node (`Hello`) that returns the shared display name.
   `client/` Godot project (`project.godot`, `rustbloom.gdextension`, a main scene). Verified by running Godot
   headless with `--quit` and checking the printed output.
6. **Luau spike** (in `shared` or a test in `client-ext`/`server`): run a script under `Lua::sandbox`, with an
   instruction-budget interrupt that kills an infinite loop. Test first.
7. **CI** (GitHub Actions): fmt, clippy, test on windows/ubuntu/macos. Godot headless smoke test added once the
   job is green.
8. **Docs/housekeeping**: `.gitignore` (target, *.db, .godot/, build output), `docs/tech/versions.md`,
   `docs/tech/decisions/0001-tile-size-and-planes.md`, `0002-postcard-1x.md`, `docs/backlog.md`, fill CLAUDE.md
   §12/§13.

## Tests
- `shared`: constants tests (e.g. 64 = 8 x 8 chunks, tick is 600).
- `server`: SQLite migrate round trip.
- Luau: sandbox blocks `os`/`io`; budget interrupt kills `while true do end`.
- Godot: headless load prints the display name from the extension.

## Commits
One per numbered step above, Conventional Commits.

## Decisions I'll make (tell-you-in-one-line, per section 11.5)
- `TILE_SIZE` = 1.0 Godot unit (1 m); humanoid ~1.8 m tall occupies one tile footprint.
- Binary format: postcard 1.x.
- Runtime-checked sqlx queries (no compile-time macros), so builds need no DB.

## Open questions
- Whether Windows is the only CI-verified target initially (macOS can't be tested locally). Proposed: all
  three in CI from day one; failures on macOS get fixed as found.
- Git remote / GitHub repo for CI: does one exist yet?
