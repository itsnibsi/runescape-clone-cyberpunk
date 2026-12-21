# Rustbloom (placeholder name)

A 3D, point-and-click, tick-based, skill-driven MMORPG in the tradition of RuneScape's mechanics, set in an original,
grounded, dystopian sci-fi world. Single-player for now: the client starts its own server and the server has the last word.
A Godot 4.8 client, a headless Rust server, rules in TOML and Luau, saves in SQLite. The project is being reworked;
`docs/STATUS.md` says where it stands.

## Layout
| Path | What |
|---|---|
| `client/` | Godot project (GDScript), models, UI; `client/addons/jig/` is the editor panel |
| `client-ext/` | Rust GDExtension the client uses for networking and shared logic |
| `server/` | the headless server, its migrations and scenario tests |
| `shared/` | Rust used by server, client and tools |
| `content/` | the game: definitions (`data/`), rules (`scripts/`), the world (`maps/`) |
| `tools/` | `studio` (project CLI), `content-check`, `sim`, asset generators |
| `docs/` | design, technical notes, plans |

## Run it
Needs Rust (CI pins 1.100.1) with a C++ compiler for Luau, and Godot 4.8; exact versions are in `docs/tech/versions.md`.
Put Godot on `PATH` as `godot`, or set `GODOT` to its console executable. `studio` below means `cargo run -q -p studio --`.

```
cargo run -q -p studio -- play
```

This builds the server and the client extension, imports the assets and starts the game. By hand: `cargo build -p server
-p client-ext`, then open `client/` in Godot and press F5 (a fresh checkout needs its assets imported first; `play` does
that). Controls and developer commands: `docs/tech/godot-tools.md`.

## Check it
| Command | When |
|---|---|
| `studio check --changed` | while working |
| `studio check` | before a push: fmt, clippy, tests, content, and the optional tools that are installed |
| `studio check --godot` | the client changed, or before a push (needs Godot) |
| `cargo run -p content-check -- --write` | after adding content |

More in `docs/tech/commands.md`; the code bar is `docs/tech/quality.md`.

## Read next
- `docs/guides/README.md`: how to add and change things.
- `docs/README.md`: which doc answers which question.
- `docs/tech/system-map.md`: where each system's code is.
- `CLAUDE.md`: the project brief and working rules, for AI sessions and people.
