---
name: verify
description: Run the checks this project's change actually needs, in proportion to its size, and report the result. Use before saying something works or before committing code.
---
# Verify

Pick from the change list (`git status --short`, plus what you edited), cheapest first; stop at the first failure
and fix it.

| Changed | Run |
|---|---|
| Any Rust, Luau, TOML or content | `cargo run -q -p studio -- check --changed` |
| GDScript | `cargo run -q -p studio -- godot scripts`, then the mode for the area: `ui`, `login`, `gallery`, `world` (needs `cargo build -p server -p client-ext`), `jig`/`plugin`/`ui-live` for addons |
| Content keys added, renamed or removed | `cargo run -p content-check -- --write` first, and commit `ids.lock` and generated files |
| Saves, items, economy, protocol (risky) | full `cargo run -q -p studio -- check`, then read the whole diff against `docs/tech/quality.md` > Review |
| A feature finished, before a push | full `studio check` |
| Look of a screen | one cropped `studio godot shot` (`docs/tech/godot-tools.md`), only if the user can't judge it in play |

Report in one or two lines: what ran and the result. On failure, show the failing lines, not the whole log. Don't
re-run passing checks after unrelated edits (docs, comments).
