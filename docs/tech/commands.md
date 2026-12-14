# Commands

Keep this current. `cargo run -q -p studio -- check` runs the format, lint, test and content checks in one go (plus `taplo`, `stylua` and `luau-lsp` when installed; `--ci` makes a missing one a failure; `--json` prints one JSON document instead: `{ok, steps: [{name, status ok|fail|skip, output, diagnostics?}]}`, with the `content-check` step's diagnostics inline). `studio build` builds the server and client extension; `studio doctor` compares installed tool versions with the pins in `.github/workflows/ci.yml` (`--json` prints `{ok, tools: [{name, pin, found, status}]}`); `studio edit` opens the Godot editor on `client/` (`GODOT`, else `godot` on PATH); `studio play [--godot <exe>] [game args]` builds, then starts the game as F5 does; `studio --root <dir> ...` says where the project is (the editor plugin uses it). `content-check --json` also has `counts` on success. The former `tools/check.ps1` and `tools/godot.ps1` are gone.

- **Scenarios:** `studio test --scenarios [--json] [--verbose] [name...]` runs `server/tests/scenarios/*.toml` against the shipped content, scripts and map on the tick-stepped `TestWorld` (each twice; the timelines and final saves must match). A scenario is a fixture (`[start]`), ordered `[[step]]`s (`talk`, `use_npc`, `interact`, `make`, `ride`, `equip`, `ability`, `deposit`, `withdraw`, `say` for dev commands, `relog` through an in-memory SQLite, `wait`, ...) and `[[expect]]`s (var, item, banked, worn, xp, charge, cache, pos, said; `after = N` checks after N steps, else at the end). Failures print the `[tick/beat]` timeline. `studio check` runs the same scenarios through `cargo test`.
- Test all: `cargo test --workspace`; lint: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`
- Build extension: `cargo build -p client-ext`
- **Jig panel:** in the Godot editor, the **Jig** bottom panel has Run Checks (`studio check --json`, a few minutes, the editor stays responsive), Playtest, the tool versions, and a filterable diagnostics list; double click a row to open the file at its line (`.tscn` and `.gd` in Godot; others in the editor named by Editor Settings `jig/external_editor`, default `code --goto {file}:{line}`). The last check is kept in `.godot/`. ADR 0023.
- **Fast Godot checks while iterating:** `cargo run -q -p studio -- godot <mode>` with `jig` (the editor panel's diagnostics model tests) and `plugin` (a headless editor loads the Jig plugin and runs `studio doctor --json` through it; needs `cargo`), `scripts` (every script compiles, ~2 s: run this
  first after editing GDScript), `ui`, `login`, `gallery`, `world` (needs the server built), `smoke`, or `shot <absolute .png>
  [game args]`. It watches Godot's output and stops at the first `SCRIPT ERROR`, parse error or `*_FAIL` (seconds, not the
  60 s / 240 s watchdog), prints one `ok` line on success, and the last 25 lines on failure. `GODOT` names the Godot console exe (else `godot` on PATH); `--timeout=N` overrides the time limit.
  The raw commands below are what it runs.
- Godot smoke test (also the `godot-smoke` CI job): `$GODOT --headless --path client -- --quit-after-smoke`
- Godot net and world smoke tests (CI too; build first with `cargo build -p client-ext -p server`; the server path is relative to `client/`): `... --headless --path client -- --quit-after-net-smoke --server=../target/debug/server.exe` prints `NET_OK:...` then restarts the server on the same database and prints `PERSIST_OK:...`, `-- --quit-after-world-smoke --server=...` prints `WORLD_OK`, and `-- --quit-after-login-smoke` / `-- --quit-after-ui-smoke` (no server needed) print `LOGIN_OK` / `UI_OK`. All fail instead of hanging: after 60 s, the world smoke after 240 s.
- In the game, `F2`, `::help` or Esc > Help lists the developer chat commands and controls.
- Play the dev view: `cargo build -p server -p client-ext`, then open `client/` in Godot and press F5: a login screen asks for a character name (remembered in `user://login.cfg`; "Log in automatically" or `-- --name=<name>` skips it), then the world opens on a database in Godot's user data directory (`-- --db=<path>` overrides) (left click walks or does the first option, right click opens the menu, `R` toggles run, middle-drag, WASD or arrows orbit, scroll zooms; on the minimap, click walks, scroll zooms it, the compass faces north and the orb toggles run; `Enter` chats, `Esc` leaves chat, else opens the screen with Edit interface; `F1` cycles the dev view (compact, full, off); in the inventory, drag moves an item, left click does its first option (gear goes on, else Use), right click lists them all; in Equipment, left click takes off; the bank is at the ticket office west of the square, Bel's stall just north of it; `::item scrip 100` in chat gives items, `::setlevel fishing 15` sets a level (`constitution` also heals you), feral dogs roam the forest edge north of the rails around (56, 56) and (66, 57): right click Attack, and cooked fish is eaten from the inventory, `::tele 25 17` puts you on that tile at once and `::tele 25 17 -1` on that level, `::tele <place>` goes to a named one (junction, salvage, canal, dog, cokeworks, highway, acres, railyard; developer builds also have them as buttons in the help window), `::run` makes run energy endless, `::die` knocks you out (to try the recovery cache), `::adrenaline 100` fills adrenaline, `::item nail_gun` and `::item nails 200` give something to shoot with, keys `1` to `0`, `-` and `=` use the ability bar, `::home` takes you back to the start (not on blocked or unmapped ones; the smoke tests and `--at=` use it), a pry bar lies in the salvage yard and a hand line on the canal bank, the workbench is in the salvage yard and the cookfire by the canal, `::var mara_errand 0` replays Mara's errand, the Line stops are at the junction (board at 41, 43), the cokeworks (282, 43) and Pleasant Acres (473, 43), the rail on y 45: right click Departures, and `--tram` and `--departures` on the dev screenshot show a tram and the board panel, `::var crossing 0` the level crossing (Marjorie, Pleasant Acres; `::tele 476 17`), and edited scripts are picked up within a second or with `::reload`; `::spawn feral_dog 3` makes creatures beside you and `::spawn clear` removes them; `::tick pause`, `::tick step 6` and `::tick resume` run the world by hand; `::show grid|collision|path|ids|interest|off` draws debug overlays, which Esc > Settings also switches). The server path defaults to `target/debug/server[.exe]` and the content folder to `content/`; override with `-- --server=<path>` / `-- --content=<dir>`. A second instance joins its own server, so for two players in one world run `server` yourself and use `GameConnection.connect_to`.
- UI gallery (build `client-ext` first, no server needed): open `client/gallery.tscn` in Godot and press F6. Its check (CI too): `... --headless --path client -- --quit-after-gallery-smoke` prints `GALLERY_OK`.
- Dev screenshot (windowed, opens a window briefly): `... --path client --resolution 1920x1000 -- --screenshot=<file.png> --server=../target/debug/server.exe` (`--menu` or `--hover` aims at Mara; `--view=yaw,pitch,distance`; `--at=x,y[,level]` goes there first, `--walk=x,y` sets off just before the picture, `--run` turns running on, `--edit` shows interface editing, `--esc` the Esc screen, `--chat` a conversation, `--items` a full inventory and dropped things, `--gear` everything worn, `--bank` or `--shop` (`--sell` for its Sell tab) those panels, `--talk` or `--line` Mara's conversation, with `--at=` beside them, `--skills` (with `--at=41,12`) fishing and the Skills window, `--make` (with `--at=22,22`) the make window, `--cache` (with `--at=` out in the open) a recovery cache, `--journal` the quest journal, `--commands` the help window, `--settings` the Settings window (`--page=Display` picks its page), `--opacity=0.5` half-solid window faces, `--show=grid,ids` overlays, `--dev` the full dev view; also prints frame and hover cost)
- Run server: `cargo run -p server -- --port 0 [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]` (`--dev` allows `::item`, `::var`, `::setlevel`, `::xp`, `::tele`, `::home`, `::run`, `::spawn`, `::tick` and `::reload` and rereads edited scripts; the other flag shuts the server down when stdin closes, which is how a client-spawned child dies with its parent; prints `LISTENING 127.0.0.1:<port>` on stdout; `--content` defaults to `content` and the server will not start if it is broken; `--db` is the SQLite file, default `rustbloom.db` in the working directory, `:memory:` for a throwaway one; `RUST_LOG=debug` shows per-tick timing on stderr)
- Type-check scripts (CI too; `luau-lsp` 1.70.1): `luau-lsp analyze --definitions=@server=content/scripts/types/server.d.luau content/scripts/server`
- Check content and scripts (CI too): `cargo run -p content-check`; after adding content `-- --write`; renaming or removing a key: `-- --rename <old> <new>`, `-- --retire <key>` (`docs/design/content.md`). `--json` prints one document `{ok, output, diagnostics}` on stdout instead of text (exit codes unchanged; bad arguments stay a usage error, exit 2). `--index` prints the content index instead (`studio content-index`): `{version, definitions: {key: {kind, file, name?, id?}}, used_by: {key: [referrer keys, or script:<path>]}}`, found by scanning the TOML and the scripts for known keys. Diagnostic codes below.
- Export maps (CI checks maps and models with `-- --check`; build `client-ext` first): `... --headless --path client -s res://addons/map_export/cli.gd`, or Project > Tools > Export maps in the editor; exporter tests: `... -s res://addons/map_export/export_test.gd`.
- After adding third-party textures: `... --headless --path client -s res://tools/stylize_textures.gd` (shrinks and flattens them into our look).
- Item art after adding an item: `... --headless --path client -s res://tools/make_item_models.gd`, `... --path client -s res://tools/render_item_icons.gd` (opens a window), then `... --headless --path client --import`.

## Schemas for the content TOML
`content/schemas/data.schema.json` (any file under `content/data/`) and `zones.schema.json` are generated from the Rust types by
`cargo run -p content-check -- --write` and must be committed with the change (a plain check fails when stale). `studio check` validates
the real content against them with `taplo check --schema`. In an editor with Even Better TOML, associate them in the workspace
settings: `"evenBetterToml.schema.associations": {"content/data/.*\\.toml": "content/schemas/data.schema.json", "content/zones\\.toml": "content/schemas/zones.schema.json"}`
(ADR 0022). By hand: `taplo check --schema file:///<abs path>/content/schemas/data.schema.json "content/data/**/*.toml"`.

## Diagnostic codes (`content-check --json`)
Each diagnostic has `code`, `severity` (always `error` for now), `category`, `file`, `key` and `line` (each null when unknown), `message`
and `action`. A code never changes meaning; new ones go at the end. `line` is the parser's line for syntax errors, else the line of the
key's `[kind.name]` header.

| Code | Category | Meaning |
|---|---|---|
| `RB-CONTENT-001` | syntax | a data file cannot be read or is not valid TOML |
| `RB-CONTENT-002` | (unused) | reserved |
| `RB-CONTENT-003` | key | a key that is badly formed or defined twice |
| `RB-CONTENT-004` | definition | wrong shape, unknown kind, or a value that is not allowed |
| `RB-CONTENT-005` | reference | points at something missing or unsuitable (item, var, shop, station, ...) |
| `RB-CONTENT-006` | map | a map file under `content/maps/` |
| `RB-CONTENT-007` | lock | `ids.lock` unreadable, out of step with the data, or refused an edit |
| `RB-CONTENT-008` | script | a server script fails to load |
| `RB-CONTENT-009` | typings | `server.d.luau` out of date (`--write`) |
| `RB-CONTENT-010` | assets | `client/assets/third_party/` and its `THIRD_PARTY.md` disagree |
| `RB-CONTENT-011` | models | an NPC or item model or icon is missing under `client/`, or an icon is not a 64 x 64 RGBA PNG |
| `RB-CONTENT-012` | schema | `content/schemas/*.schema.json` out of date (`--write`) |
| `RB-CONTENT-013` | cycle | recipes that make an item from itself, however indirectly |

Dev screenshots: `--screenshot=` is saved relative to the directory you launch from, not to `client/`, so give an
**absolute path** (a `../target/...` path silently wrote nothing). Run one screenshot at a time with a timeout, and check
the file exists before the next. Last checked 2026-12-13: all of `--items --gear`, `--menu`, `--edit`, `--settings`,
`--esc`, `--bank`, `--talk`, `--skills --at=41,12` work at 1600x900.

Cropped, small pictures (cheaper to look at; `docs/plans/2026-12-14-dev-tools-overhaul.md`): `cargo run -q -p studio -- godot shot <abs.png>
[flags]`. `--crop=x,y,w,h` saves that part of the screen; `--around=self|npc/<key>|ui/<window>|x,y` a box around that, grown by
`--pad=<px>` (80) and at least `--min=<w>x<h>` (320x240); `--window=WxH` sizes the window (default 1920x1080). `--at=<place>` also
takes a named place (`--at=arena`), `--cmd="::spawn feral_dog;::hurt 5"` sends commands after `--at=` (`;` between). The result line
gives the size saved. (PowerShell splits unquoted `--at=41,12` and `--cmd=::spawn dog`; quote such arguments, e.g. `"--at=41,12"`.
`studio` itself does no argument repair, and the `.ps1` shims no longer repair them either.)

The arena: `::tele arena` (or `--at=arena`) stands you in an empty flat square at x 0..63, y 512..575 (square 0, 8), far from the
world, made by `client/tools/make_arena.gd` into `client/areas/dev/arena.tscn`. Nothing is in it until you spawn it
(`::spawn`, `::item`, ...). It is not yet kept out of release builds (there is no release pipeline; do it when there is one).
The arena is a "studio" (`client/scripts/area_look.gd`, a table by map square for now, per region once regions are data): a flat
grey floor on an even grey background, neutral light, and no sky, skyline, drones, bats or embers. Exporting the maps is safe
again: the cokeworks and Pleasant Acres scenes now hold the NPCs and workbench that had only been written into the map files.
