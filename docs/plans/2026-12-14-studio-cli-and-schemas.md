# Bloombench 0b: Unified `tools/studio` CLI and TOML schemas

Status: **proposed 2026-12-14, waiting for approval.** Part of [m3-bloombench.md](m3-bloombench.md) (Priority 0 — Critical). Depends on `done/2026-12-14-studio-toolchain-pins.md`.
Goal: replace split PowerShell/loose tool invocations (`tools/check.ps1`, `tools/godot.ps1`, `content-check`) with one cross-platform Rust CLI crate (`tools/studio`) used identically by developers, Godot Bloombench, and CI.

## Scope
- **New workspace member `tools/studio` (binary `studio`):**
  - Never use the placeholder `"Rustbloom"` in crate or binary names (`CLAUDE.md`).
  - Subcommands: `doctor` (checks pinned Rust, Godot, `luau-lsp`, `taplo`, `stylua`, `nextest` versions), `check` (`fmt`, `clippy`, `content-check`, `taplo`, `luau-lsp`, `stylua`, map check), `test` (`nextest` + doctests + Godot smoke modes), `godot` (`scripts|ui|login|gallery|world|smoke|shot|arena`), `export-maps`, and `build` (`server` + `client-ext`).
  - Port the PowerShell error-fast-stop log watcher and `--crop` / `--around` argument handling from `tools/godot.ps1` into cross-platform Rust so Linux and macOS developers get the same fast checks.
  - Keep `tools/check.ps1` and `tools/godot.ps1` temporarily as thin deprecated shims calling `cargo run -p studio -- ...` until workflows migrate.
- **Machine-readable diagnostics:**
  - Add `--json` output and stable error codes (`RB-CONTENT-001`, etc.) with file, line/key, category, and suggested action to `content-check` (shared library or integrated into `studio check`).
- **TOML schemas for Taplo:**
  - Generate JSON Schemas for `content/data/*.toml` (`items`, `npcs`, `objects`, `quests`, `recipes`, `shops`, `abilities`, `vars`) and `content/zones.toml` from `shared::content` definitions (`schemars` or explicit schema generator, snapshot-tested with `insta`).
  - Configure `taplo.toml` so editors get field autocomplete, enum values, and descriptions without duplicating Rust's semantic validation.

## Tests and checking
- CLI unit/integration tests for `studio` subcommands, exit codes, and `--json` diagnostic schema.
- `insta` snapshot tests for generated JSON Schemas and formatted diagnostic output.
- Verify CI calls `studio` commands cleanly on Windows, Linux, and macOS; update `docs/tech/commands.md` and `docs/tech/system-map.md`.
