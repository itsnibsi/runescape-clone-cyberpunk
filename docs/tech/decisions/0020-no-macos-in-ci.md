# 0020 No macOS in CI for now

## Decision
CI (`rust`, `godot-smoke`) runs on Windows and Linux only. The macOS legs, the macOS `cargo-nextest` and Godot downloads and their checksums are removed from `.github/workflows/ci.yml`.

## Why
macOS is not a platform we play or develop on yet, and its legs cost the most CI time and produced the most platform-only surprises (a missing Godot universal build, a timing-sensitive test). Windows and Linux cover the two platforms in use.

## Costs
- macOS stays a supported target on paper but is untested; breakage can accumulate unseen.
- To re-add: restore `macos-latest` in both matrices, the nextest `universal-apple-darwin` asset and the Godot `macos.arm64.zip` asset with their pinned checksums (Godot 4.8 has no universal build; `macos-latest` is arm64).
