# Commands

The daily set. Playing, in-game dev commands, screenshots, raw Godot runs, map export and art: `godot-tools.md`.
Content diagnostics and schemas: `docs/design/content.md`. `studio` is `cargo run -q -p studio --` (all of it is
cross-platform; `--root <dir>` says where the project is). Keep this page short: details go to the owning doc.

## Check (pick by the size of the change; `quality.md`)
| Command | Does |
|---|---|
| `studio check --changed` | only the checks the working-tree diff touches (crates, content, TOML, Luau, GDScript). Any change under `content/` also runs the tests that read it |
| `studio check` | fmt, clippy `-D warnings`, `cargo test --workspace`, content-check, plus taplo (format and schemas), stylua, luau-lsp and cargo-deny when installed |
| `studio check --godot` | builds server and client extension, then `studio godot` scripts, smoke, net, world, editor, login, ui, workbench, gallery, jig and maps. Needs Godot 4.8 (`GODOT=<exe>`). Run it when `client/`, `client-ext` or maps changed, and before a push |
| `studio check --ci` | like `check`, but a missing tool is a failure |
| `studio check --json` | one document `{ok, steps: [{name, status, output, diagnostics?}]}` (the Jig panel uses it) |
| `studio look [name...]` | photographs the places of `client/tours/world.txt` in one run (about 3 s each): one file a place and a sheet of them all in `target/look/`, with the frame time, draw calls and people at each |
| `studio art neon [kit...]` | builds the neon kits with Blender (`BLENDER=<exe>`) and imports them (`docs/design/neon-kit.md`) |
| `studio godot <mode>` | `scripts` (every GDScript compiles; run first after editing GDScript), `smoke`, `net`, `world`, `login`, `ui`, `gallery`, `workbench`, `maps`, `jig`, `plugin`, `ui-live`, `shot`, `arena`, `route` (`godot-tools.md`) |
| `studio godot drive <steps.txt>` | does a job in the map editor from a list of clicks and keys, on a copy of the content in `target/drive/`; prints how many steps it took and leaves pictures in `target/drive/shots`. The step language is at the top of `client/scripts/editor/editor_drive.gd` |
| `studio godot play-bot <name>` | plays `client/plays/<name>.txt` with real clicks and leaves a video, stills and a report in `target/bot/<name>/` (`godot-tools.md`) |
| `studio doctor [--strict] [--json]` | installed tools against the CI pins |

Checks run side by side, four at a time, and a failing one prints every problem it found. `--root <dir>` works on another copy of the
project; a folder that is not one is refused.

`studio godot` fails on a `SCRIPT ERROR`, `ERROR:`, parse error or `*_FAIL`, lists every one it met, and prints one `ok` line or the last
lines of output; `GODOT` names the Godot console exe (else `godot` on PATH); `--timeout=N` overrides the limit.
CI (`.github/workflows/ci.yml`) runs the tests with `cargo nextest run` plus `cargo test --doc`.

## Test
- `studio test` (= `cargo test --workspace`); one crate: `cargo test -p <crate>`; one test: `cargo test -p server <name>`.
  `cargo nextest run -p server` is a faster loop for server work, if installed.
- **Scenarios:** `studio test --scenarios [--json] [--verbose] [name...]` runs `server/tests/scenarios/*.toml` on the
  tick-stepped `TestWorld`, each twice (timelines and final saves must match). A scenario is a fixture (`[start]`),
  ordered `[[step]]`s (`talk`, `use_npc`, `interact`, `teleport`, `set_var`, `say`, `make`, `ride`, `equip`, `ability`,
  `deposit`, `withdraw`, `recover_cache`, `relog`, `wait`; `server/src/scenario.rs`) and `[[expect]]`s (var, item, banked, worn, xp, charge, cache, pos, said; `after = N`).
  Failures print the `[tick/beat]` timeline (`SAY`, `MSG`, `VARS`, `INV`, `STEP`, `SCRIPT` with script cost against
  the 100 000 budget). `cargo test` runs them too.
- **Chat line:** on a dev build `Tab` after `::` completes the command (whole name when one fits, the shared part when several do, then each further `Tab` cycles the fits).
- **`::inspect [x y]`**, **`::inspect npc <id>`**, **`::inspect player <id>`**, **`::inspect item <id>`** (dev server): for a tile, its collision flags, who stands on it (players, NPCs with health, target, home and path
  left) and the objects that cover it; for a creature, its definition, health, leash, sight, target and timers; for a player,
  position, work and path; for a ground item, what it is, whose it is and when it goes. `server/src/world/inspect.rs`. In a debug build `Alt`+click in the world runs it on the nearest thing under the pointer (creature, ground item, object, recovery cache), else the tile.
- **World Doctor:** `studio world-doctor [--json]` (`content-check --world`) walks the world from the start and the Line stations, up and down
  every ladder and staircase, and lists what nobody can reach, ways between levels that land on a wall, and anchors that are
  walled in. Prints a summary when clean. `studio check` runs the same checks as part of `content-check`.
- **Layout lint:** `content-check --layout [--area x0,y0,x1,y1]` (town-planner checks on the built maps; `tools/content-check/src/layout.rs`).
  `ERROR` (exit 1): two copies of one object, a solid object on no ground or in water, an NPC on a blocked tile.
  `warn`: overlapping solid objects, steep walks (0.75 m a tile or more), track steeper than 0.3 m a tile, ground walled off with
  something usable or someone in it, buildings with no reachable side, usable things with room for fewer than 3 people, one-tile
  corridors 5+ long, lamps stacked on one tile, and with `--area` the walkable ground over 12 tiles from any lamp, plus a
  character plan sheet of the area (north up). Run it on a copy of `content/` with `--write` applied if ids are mid-edit.
- **Load benchmark:** `cargo run --release -p server --bin bench_tick -- [--players 1,50,200,500] [--npcs 100] [--ticks 200] [--seed 1] [--area 120] [--activity 10] [--steering 0] [--online] [--json]`
  populates the real content world with N seeded players doing walk/gather/fight/chat and prints mean, p95, p99 and max per stage group
  plus encode time; exit 1 if p99 is over 50 ms. Equal `digest` and `out` lines mean two builds behave identically. `docs/tech/performance.md`.
- **Route benchmark:** `studio bench-route [--json]` (a release build of `server/src/bin/bench_route.rs`) puts a player at Junction,
  Cokeworks, the Highway and Pleasant Acres on the real content, walks 12 tiles at each with every creature alive, and times
  each tick against the 50 ms budget (average, p99, max, and the `::trace stages` split). Exit code 1 if a stop goes over. 
  The client half is `studio godot route` (windowed, about a minute, `target/route_client.json`): the same stops plus the market, with the world's
  build, 300 idle frames and a 12-tile walk each, vsync off, overlays at their defaults. It judges p99 <= 16.67 ms and no frame over
  50 ms (`tools/studio/src/route_client.rs`) and also lists draw calls and nodes, the built squares' meshes, lights and shadow casters, and the map-building steps by kind (data, model, input, land, water, objects, attach, free) with count, total and worst time, which says where a long frame came from. `studio bench-route --both` prints the server numbers, then
  the last client run. Frame times are for the machine you run it on; the release figure is yours from an F5 session. Code:
  `client/scripts/route_profile.gd`.
- **Repro bundles:** on a dev server `::trace capture [name]` writes `repro/<name>.json`: the seed and every input the world was
  given each tick since the server started, with the world's digest at that moment. `studio replay repro/<name>.json` builds the
  same world from `content/` and feeds it the inputs; it passes if the digest matches. A bundle says `complete: false` when
  scripts were reloaded (`::reload` or an edit) or more than 200 000 inputs came in, since a replay cannot follow that. Code:
  `server/src/repro.rs`, `setup.rs`, `bin/replay.rs`. `::trace stages` prints where the tick's time went since you last asked (input, interaction, movement, combat, npcs, upkeep, views: average and worst, in microseconds; `server/src/world/clock.rs`). The Jig Trace tab drives these (`godot-tools.md` > Jig Trace tab).
- Snapshot tests use `insta`: review with `cargo insta review` (or accept by moving `.snap.new` files when it is absent).

## Build and play
- `studio build` (server and client extension), or `cargo build -p server -p client-ext`; then F5 in Godot on
  `client/`, or `studio play [--fast] [--godot <exe>] [game args]` (`--fast` uses the faster-starting release server). `play` imports
  new assets first (twice: a fresh checkout needs two passes); after a pull, plain F5 may show pink boxes until the editor
  or `play` has. `studio edit` opens the editor on `client/`.
- Server alone: `cargo run -p server -- --port 0 [--db <path>|:memory:] [--content <dir>] [--exit-on-stdin-close] [--dev]`
  prints `LISTENING 127.0.0.1:<port>`; `--dev` allows the `::` commands and rereads edited scripts, data and maps; `RUST_LOG=debug`
  shows per-tick timing.
- For others to join: `server --online`, with `--bind`, `--tls-cert`, `--tls-key` and `--max-players` (`docs/guides/host.md`).

## Content
- `cargo run -p content-check` checks content and scripts, every problem with its file and line, and lists texts that still say TODO; `-- --write` after adding content (ids, typings, schemas);
  `-- --rename <old> <new>`, `-- --retire <key>`; never edit `ids.lock` by hand. `--json`, `--index`, `--quests`.
- The data editor (`F6` in the game) does what `studio new` does with forms; `studio new` is for scripts and terminals.
- `studio new <item|npc|object|resource|recipe|shop|ability|skill|quest> <name> [--at x y]` writes starter content that
  passes `content-check` (into `content/data/`; a quest also gets a script and a scenario). `--at` also stands an npc,
  object, resource or shopkeeper on that tile of the map. A new item gets a placeholder model and icon.
- `studio content-index`, `studio quest-graph`: JSON for the Jig Content and Quests tabs.
- `studio sim combat npc.feral_dog --attack 10 --strength 10 --defence 8 [--accuracy N --damage N --armour N --speed BEATS --constitution N] [--json]`: hit chances, damage per swing and seconds to win or lose, worked out from the shipped combat scripts' formulas (`combat/formulas.luau`, asked through `ScriptHost::formula`; an average, not a seeded run). `studio sim loot npc.feral_dog`: chance and count per drop, value per kill, kills for even odds. `studio sim progression fabrication --from 1 --to 30 [--json]`: turns and minutes per level, taking the best XP-per-beat method open at each level (gathers and recipes, burns counted; chances are the game scripts' `gather_chance` and `burn_chance` formulas, from `shared/chances.luau`). For recipe skills it adds `materials`: the turns of other skills the recipes eat (a gather costed at the chance it has where it opens, so the slowest case; made inputs walked back to what feeds them), what is only bought or dropped, and `dead_ends`, inputs nothing gathers, makes, sells or drops. Tools and the supplier skill's own level are not counted yet. `studio sim progression --for quest.crossing [--have salvaging=3 ...]`: the time to meet a quest's skill checks, read from "<Skill> <level>" in its `requires` lines (journal text, so only what those say) from the levels given (default 1). `studio sim verify [--seed N --count N]`: rolls that many seeded kills of every placed creature that drops something through the real server (`World::sample_drops`), and compares them with the labs' averages within 5 standard errors. Exit 2 and a list of what drifted if they disagree. Same seed, same answer. Also a unit test in `tools/sim`, so `studio check` runs it. Crate `tools/sim`.
- Luau types: `luau-lsp analyze --definitions=@server=content/scripts/types/server.d.luau content/scripts/server`.

## Plans and status
- `studio plans` lists every plan in `docs/plans/` with its frontmatter status; `studio plans --open` hides done ones.

## Jig (the Godot editor panel)
Tabs: Overview (Run Checks = `studio check --json`, Playtest, tool versions, a diagnostics list; double click opens the
file at its line, with Editor Settings `jig/external_editor`, default `code --goto {file}:{line}`), Content, Quests, UI
and Trace. Code: `client/addons/jig/`. ADR 0023, 0024 and 0026.
