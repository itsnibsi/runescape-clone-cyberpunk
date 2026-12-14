# Bloombench 0a: Toolchain pins, test crates, and CI

Status: **done 2026-12-14; CI green on PR #2 (Windows and Linux; macOS dropped from CI, ADR 0020; nextest, taplo, stylua, luau-lsp, Godot 4.8 smoke). Left for later: the bootstrap check moves to `studio doctor` (studio CLI plan); the local Godot stays 4.7.2 until you upgrade it.** Part of [m3-bloombench.md](m3-bloombench.md) (Priority 0 — Critical).
Goal: update pinned versions to current stable releases and standardize Rust/TOML/Luau/Godot test tooling before building Bloombench on top.

## Scope
- **Verify and pin latest versions** (recording exact versions and checksums in `docs/tech/versions.md`):
  - Godot **4.8 stable** (replacing `4.7.2` in `versions.md`, `client/project.godot`, `tools/godot.ps1`, and `.github/workflows/ci.yml` SHA-512 downloads) after reading the 4.7→4.8 migration guide.
  - Latest stable **Rust** (`1.100.1+`) and compatible **`godot` (`gdext`)** crate feature in `Cargo.toml`.
  - Latest **`luau-lsp`** (checksum-pinned in `ci.yml`), **`taplo`**, and **`stylua`** (with repo config `.stylua.toml` / `taplo.toml`).
- **Add Rust testing crates** (dev-dependencies after crates.io verification):
  - **`cargo-nextest`** (`>= 0.9.150`) as the default isolated test runner in CI, plus explicit `cargo test --doc` for doctests.
  - **`insta`** for snapshot testing generated typings, diagnostics, schemas, and map metadata.
  - **`proptest`** for property-based fuzzing/shrinking on `shared` pathfinding, inventory, and varbits.
- **Formatting and Luau hygiene:** enforce `taplo fmt --check` and `stylua --check` on `content/scripts/server` in CI.
- **Bootstrap check:** document a single developer setup check verifying pinned tool versions on Windows and Linux.

## Explicitly out of scope
- Making `GdUnit4` mandatory in CI (deferred to a spike in the UI Inspector plan after 4.8 compatibility is proven).

## Tests and checking
- Full `.github/workflows/ci.yml` matrix passes on Windows and Linux: `fmt`, `clippy`, `nextest`, `cargo test --doc`, `content-check`, `luau-lsp`, `taplo`, `stylua`, and all Godot headless smoke tests (`EXT_OK`, `EXPORT_OK`, `MAPS_OK`, `NET_OK`, `WORLD_OK`, `LOGIN_OK`, `UI_OK`).
- Record any breaking Godot 4.8 / `gdext` changes in `docs/tech/decisions/`.
