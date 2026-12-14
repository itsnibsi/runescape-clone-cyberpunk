# Bloombench 0b: `tools/studio` CLI (2a) and diagnostics + schemas (2b)

Status: **approved 2026-12-14. 2a done (ADR 0021, accepted 2026-12-14). 2b: diagnostics done (codes per category, not per message); schemas in progress.** Part of [m3-bloombench.md](m3-bloombench.md) item 2 (Priority 0).
Depends on `done/2026-12-14-studio-toolchain-pins.md`. Split in two so each lands and is checked on its own:
**2a** is a faithful port (no new behaviour), **2b** adds new output formats on top of it.

## 2a. The CLI (port the PowerShell, same output)
- New workspace member `tools/studio`, binary `studio` (no "Rustbloom" in names). Run as `cargo run -q -p studio -- <cmd>`.
- Subcommands, each keeping today's one-line-per-step output and exit code 0/1:
  - `check`: `fmt`, `clippy`, `test`, `content-check` exactly as the old `tools/check.ps1` did. `taplo`, `stylua` and `luau-lsp` steps
    run when installed and are skipped with a visible `skip` line when not; `--ci` makes a missing tool a failure.
  - `godot scripts|smoke|ui|login|gallery|world|shot`: port of the old `tools/godot.ps1` (fail-fast on the first error line,
    per-mode time limit, last 25 lines on failure, `--window`, `--crop`, `--around` pass-through). Rust receives clean
    arguments, so the PowerShell colon/comma repair code is simply dropped.
  - `doctor`: reports Rust, Godot, nextest, taplo, stylua, luau-lsp against the pins. The pins are read from the `env:` block
    of `.github/workflows/ci.yml`, so there is one source and no new file to drift.
  - `build`: `cargo build -p server -p client-ext`.
- Godot binary: `GODOT` env var, else `godot` on PATH, else a clear error. The hard-coded `D:\Tools\...` path goes away
  (you set `GODOT` once; I will tell you the exact line).
- `tools/check.ps1` and `tools/godot.ps1` were shims for a short while, then deleted (2026-12-14).
- **Not in 2a:** `export-maps`, `arena`, nextest-first `test` (CI keeps its own steps for now). CI is switched to `studio`
  in a later small commit, after it has run green on both Windows and Linux locally and in a PR.

## 2b. Diagnostics and schemas (after 2a is approved in use)
- `content-check --json` and `studio check --json`: stable codes (`RB-CONTENT-001`...), file, line or key, category, suggested action.
  Existing messages get codes; the code list lives in `docs/tech/commands.md`.
- JSON Schemas for `content/data/*.toml` and `content/zones.toml`, generated from the `shared::content` types
  (`schemars` if the version checks out, else a small explicit generator), `insta` snapshots, wired into `taplo.toml`.
  Schemas cover shape, enums and descriptions only; semantic validation stays in Rust.

## Tests and checking
- Unit tests on the pure parts: the Godot output classifier (ok / fail / timeout lines), per-mode specs, CI env parsing for
  `doctor`, `--crop`/`--around` pass-through. Integration test: `studio` against a fake "godot" script that prints a
  scripted log, checking verdict and exit code.
- Manual proof for 2a: `studio check` and `studio godot scripts|ui|world` give the same results as the PowerShell scripts
  on this machine; then Linux through a CI PR.
- 2b: snapshot tests for schemas and diagnostics; a deliberately broken TOML shows its code and line.
- Docs in the same commits: `docs/tech/commands.md`, `docs/tech/system-map.md`, `CLAUDE.md` Commands section.
- Decision record: ADR for "one Rust CLI, pins read from ci.yml".
