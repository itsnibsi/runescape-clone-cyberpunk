# 0021: One Rust CLI (`studio`), with tool pins read from `ci.yml`

Status: accepted 2026-12-14. Part of Milestone 3 (`docs/plans/done/2026-12-14-studio-cli-and-schemas.md`).

## Decision
Developer and CI checks live in one cross-platform crate, `tools/studio` (binary `studio`): `check`, `build`, `doctor`, `godot <mode>`.
The PowerShell scripts `tools/check.ps1` and `tools/godot.ps1` were replaced (shims first, then deleted). The tool pins stay in the `env:` block of
`.github/workflows/ci.yml`; `studio doctor` reads them from there. `studio` has one dependency, `serde_json`, for `check --json`.

## Why
- The PowerShell scripts worked only on Windows, and the Godot one spent half its length repairing arguments PowerShell had mangled.
- A second pins file would drift from CI; CI is where a wrong pin actually breaks something.
- The Godot path was hard-coded to one machine; it is now `GODOT`, else `godot` on PATH.

## Consequences
- `cargo run -p studio` compiles on first use; the shims pay that cost once.
- CI still runs its own steps (nextest, per-tool jobs). Switching them to `studio` is a later, separate change.
- `doctor` exits 0 unless `--strict`, because most tools are optional locally (ADR 0019).
