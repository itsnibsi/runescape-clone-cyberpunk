---
name: verify
description: Run the few checks this project needs before committing code or pushing, and report the result. Not for between edits or while iterating with the user.
---
# Verify

Not between edits: while iterating, run nothing and let the user's playtest find problems. Before a commit or push,
pick from the change list (`git status --short`, plus what you edited), cheapest first; stop at the first failure and
fix it. Run anything over a minute in the background.

| Changed | Run |
|---|---|
| Committing Rust, Luau, TOML or content | `cargo run -q -p studio -- check --changed` |
| GDScript | `cargo run -q -p studio -- godot scripts` only. Other smoke modes only when chasing a bug they would show; CI runs them |
| `content/ui` | `cargo run -q -p studio -- check --changed`, then `godot ui` and `godot gallery`: the whole client is drawn from it |
| Content keys added, renamed or removed | `cargo run -p content-check -- --write` first, and commit `ids.lock` and generated files |
| Saves, items, economy, protocol (risky) | full `cargo run -q -p studio -- check`, then read the whole diff against `docs/tech/quality.md` > Review |
| Before a push | full `studio check` |
| Look, feel or behaviour in play | nothing: launch the game for the user and say what to try |

Report in one or two lines: what ran and the result. On failure, show the failing lines, not the whole log. Don't
re-run passing checks after unrelated edits (docs, comments).
