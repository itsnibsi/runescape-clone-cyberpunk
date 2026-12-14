# 0019 Toolchain pins: Godot 4.8 in CI with gdext `api-4-7`

## Decision
Pin CI (`rust`, `luau-types`, `godot-smoke`) to Rust `1.100.1`, Godot `4.8-stable`, `luau-lsp 1.71.0`, `cargo-nextest 0.9.152`, `StyLua 2.7.0`, and `taplo 0.10.0`, while keeping `godot` (`gdext`) `0.5.6` on feature `api-4-7`, `compatibility_minimum = 4.7` in `client/rustbloom.gdextension`, and `"4.7"` in `client/project.godot`.

## Why
`godot` `0.5.6` is the latest release on crates.io and upstream `gdext` `master`, and `api-4-7` is its highest API feature (`api-4-8` does not exist yet). Godot 4.8 loads GDExtensions built against `compatibility_minimum = 4.7`, and keeping `"4.7"` in `project.godot` lets developers still on local Godot `4.7.2` open and run the project without version-feature errors.

## Costs
- New Godot 4.8-only C++/GDExtension APIs are not exposed to Rust until `gdext` publishes `api-4-8`.
- Local developers without `taplo`/`stylua` installed rely on CI or manual checks until `tools/studio doctor` lands.
