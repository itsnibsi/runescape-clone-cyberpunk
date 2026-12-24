# Playing, dev commands, screenshots and Godot runs

Section index: Playing · In-game dev commands · Places · Screenshots · The arena · UI gallery · Workbench · Raw Godot runs ·
Jig Trace tab · Raw Godot runs · Maps and art. `$GODOT` is the Godot console exe (4.8); `...` below means `$GODOT`.
`studio` is `cargo run -q -p studio --` (`commands.md`).

## Playing
`studio play` (builds, imports, starts), or `cargo build -p server -p client-ext`, then open `client/` in Godot and press F5. A login screen asks for a name
(remembered in `user://login.cfg`; "Log in automatically" or `-- --name=<name>` skips it); the world opens on a
database in Godot's user data directory (`-- --db=<path>` overrides). The server path defaults to
`target/debug/server[.exe]`, content to `content/` (`-- --server=`, `-- --content=`). A second instance joins its own
server; for two players in one world run `server` yourself and use `GameConnection.connect_to`.

Controls (`docs/design/interaction.md`, Steering): `WASD` and `QE` move, right-drag steers, left-drag looks, `F` uses, `Tab` targets, `V` dodges,
`Space` jumps, `R` runs or walks; left click does the first option, right click opens the menu, scroll zooms, `M` opens the world map (keys can be
rebound in Settings). Minimap: click walks, scroll zooms, the compass faces north, the orb toggles run. `Enter` chats,
`Esc` leaves chat or opens the Esc screen (Edit interface). `F1` cycles the dev view (compact, full, off); `F2`, `::help`
or Esc > Help lists dev commands. Inventory: drag moves, left click does the first option, right click lists all.
Equipment: left click takes off. Keys `1` to `0`, `-`, `=` use the ability bar.

Launching it for the user to test (Claude): build as above, then run `& $env:GODOT --path client` in the background.
Add `-- --cmd="::tele market"` (or other dev commands) to start them where the new thing is.

## In-game dev commands (dev server, `--dev`)
- Typing less: `Up` and `Down` in the chat box walk through what you sent, `Tab` completes a command, and `;` chains them
  (`::tele market; ::item pry_bar; ::setlevel attack 20`). `::find dog` searches the item, creature, var and place names.
- Items and stats: `::item scrip 100`, `::item nail_gun`, `::setlevel fishing 15` (`constitution` also heals), `::xp`,
  `::adrenaline 100`, `::snap` (clicks move you at once), `::die` (try the recovery cache).
- Starting over: `::reset skills`, `::reset items` (bag, gear, bank, implants, recovery cache, buy-back), `::reset quests`
  (every var), `::reset all` (a new character, at home; `::arrive` for the cart). `::setlevel all 50` does every skill.
- Savestates: `::save prefight` keeps your whole character, position included, and `::load prefight` makes you that again;
  `::saves` lists them. Every `::reset` and `::load` first leaves `undo`, so `::load undo` takes it back. Kept in
  `dev/states/` beside the database. Items they make or unmake are audited; a `::trace` replay does not have the files.
- Fighting: `::god` (no damage, until you log out), `::kill` (what you are fighting dies, with XP and drops),
  `::drops feral_dog` (the rates over 1000 kills; makes nothing).
- Skipping the walk and the wait: `::goto mara` (beside the nearest of that name), `::goto 17 19` (as near that
  tile as can be), `::bank` (opens anywhere), `::stops`
  (know every Line stop), `::respawn` (the dead and the picked up come back now), `::speed 10` (the game runs 1 to 20
  times faster, until you log out).
- `::arrive` rides in on the cart again, as a new character does on first login. A server started with `SKIP_ARRIVAL` set
  (every `studio godot` run) puts new characters straight at the spawn.
- `::plan` (client side) shows the world around you from above as a color-coded plan: ground, buildings, cargo, the Line,
  people, and a pink arrow out of the front of screens, signs, billboards and lamps. A front with a wall in its face and a lamp post in the middle of a street get a red ring, and are printed as `PLAN_WARN:` lines. For holding a place up against a plan drawing. `studio godot shot <png> --at=x,y --plan=<tiles across>` saves one.
- Moving: `::tele 25 17 [level]`, `::tele <place|mark>`, `::home`. `::jump <place|mark>` or `::jump 25 17 [level]` is the same move
  announced a beat ahead (`in=<ticks>` for another notice): the way a clinic return or a metro will work, so the client builds the place
  first; walking calls it off. `::tele` stays instant. Bookmarks: `::mark <name>` saves where you stand, `::marks`
  lists, `::unmark <name>` removes; kept in `dev/marks.toml` beside the database (git-ignored, dev server only). A mark wins
  over a built-in place of the same name (`::tele place:<name>` still reaches that).
- Look at things: `::hit <hit|miss|guarded|sure|overtime> [n]` a splat with no damage behind it, `::hurt <n>` (never to 0),
  `::heal <n|full>`, `::effect <bleeding|stunned|guarding> [seconds]` (shown only), `::clear` (what `::spawn` made),
  `::help [word]` (built from the one table in `shared/src/commands.rs`; a test fails if a command is missing here or
  there). `::inspect` and `::trace` are in `commands.md`.
- Quests: `::var mara_errand 0` replays Mara's errand; `::var crossing 0` the level crossing (Marjorie, `::tele 476 17`).
- World: `::spawn feral_dog 3`, `::spawn clear`; `::tick pause|step 6|resume`; `::show grid|collision|path|ids|interest|spawns|height|chunks|ui|off` (`height` tints tiles by ground height (a fixed scale, blue at -1.5 m to red at 4 m, so a height keeps its colour wherever you stand; level ground is barely tinted) and draws a white contour line every 0.5 m, bolder every 2 m; `chunks` outlines the 5 x 5 map squares around you by streaming state, with its `x, y` faintly on the ground at its middle: green drawn, cyan built and waiting, yellow being built, white wanted, grey no map; `spawns` draws each NPC's home tile, its wander box in yellow and a fighter's leash box in red; `ui` outlines the Control under the pointer and lists its path, rect, variation, mouse filter and layout problems; debug builds only)
  (also in Esc > Settings); `::reload` (edited scripts are also picked up within a second) `::reload maps`
  and `::reload data` (definitions, maps and scripts, all or none).
- Looking at the picture itself: Esc > Settings > Developer > View as (wireframe, see-through, unshaded, lighting only, normals,
  overdraw) and Show (hide terrain, water, scenery, characters, items). Or `::view wireframe` (and so on), `::view reset`. Debug builds only; a restart is always back to normal.
- Once at login (debug builds): `-- --cmd="::tele 476 17;::var crossing 2"` (the Quests tab's Playtest uses it).

## Places
Anchors are in `content/anchors.toml` (built into the binaries, so rebuild after editing; ADR 0027). `::tele`, `--at=`
and a scenario's `start.at` take an alias, `region.place` (`junction.bank`) or the full key; the help window has a button
for each. `content-check` fails on an anchor that is walled in or cut off (`isolated = true` for the arena).

| Region | Aliases |
|---|---|
| Junction (start) | `junction`, `salvage` (pry bar, workbench), `canal` (hand line, cookfire), `dog` (feral dogs), `hill`, `pit`, `railyard` |
| Along the Line | `market`, `cokeworks`, `highway`, `acres` |
| Grainhold | `grainhold`, `solar`, `siding`, `greenhouse`, `sheep`, `portal`, `parliament`, `elevator`, `lastlight` |
| City | `city`, `founders`, `undercroft` |
| Other | `arena`; `intro1`, `intro2` (and their `...end`) for the arrival shots |

## Screenshots
While playing (debug builds): `::shot [name] [seconds]` saves the frame (after a delay, if given) to `target/shots/<name>.png`, or under the date and time.
To play it by computer use, request access by the Godot exe's full path (it is not an installed app, so no name
matches) and ask for full-screen control: the game ignores background clicks.

For a run of its own, prefer the cropped kind (cheaper to look at): `studio godot shot <absolute.png> [flags]`.
- `--crop=x,y,w,h`; `--around=self|npc/<key>|ui/<window>|x,y` with `--pad=<px>` (80) and `--min=<w>x<h>` (320x240);
  `--window=WxH` (default 1920x1080); `--at=<place>|x,y[,level]`; `--cmd="::spawn feral_dog;::hurt 5"`.
- `--at=` takes a place or a `::mark` name too; `--cam=yaw,pitch,zoom` (same as `--view=`); `--wait=<s>` settles longer;
  `--seed=<n>` seeds the server (env `JIG_SEED`, dev server only); `--no-ui` hides the interface; `--only=inventory,skills`
  puts away every other window. Other modes of `studio godot` are listed in `commands.md`. `studio godot arena <abs.png> [flags]` is a shot of yourself in the empty arena
  (`--at=arena --around=self` unless you give your own): `... arena C:/x.png "--cmd=::spawn feral_dog;::hit sure 9"`.
- Scene flags: `--menu`/`--hover` (aim at Mara), `--view=yaw,pitch,distance`, `--walk=x,y`, `--run`, `--edit`, `--esc`,
  `--chat`, `--items`, `--gear`, `--bank`, `--shop` (`--sell`), `--talk`/`--line`, `--skills` (`--at=41,12`), `--make`
  (`--at=22,22`), `--cache`, `--journal`, `--commands`, `--settings` (`--page=Display`), `--opacity=0.5`,
  `--show=grid,ids`, `--dev`, `--tram`, `--departures`, `--map`, `--fight`, `--abilities`, `--implant`, `--say="::cmd"`,
  `--select=<name>`. The full list heads `client/scripts/dev_screenshot.gd`. Also prints frame and hover cost; `--costs` says what each part of the picture costs (`dev_costs.gd`).
- Raw: `... --path client --resolution 1920x1080 -- --screenshot=<file.png> --server=../target/debug/server.exe [flags]`.
- Give an **absolute path** (relative ones are saved from the launch directory; `../target/...` silently wrote
  nothing). One screenshot at a time, with a timeout; check the file exists before the next. In PowerShell, quote
  arguments with commas or spaces (`"--at=41,12"`); `studio` does no argument repair.

## The play bot
`studio godot play-bot <name>` plays `client/plays/<name>.txt` in the real game with real clicks, and leaves `video.mp4`, `sheet.jpg`,
`stills/` and `report.md` in `target/bot/<name>/`, to judge from a phone. The step language is at the top of
`client/scripts/play_bot.gd`. By itself it fights back, eats when low and steps off a marked tile after 0.3 to 0.6 s. Two at a time
run well on the user's machine; frame times then say nothing. The video needs `ffmpeg`. Not run by CI: it shows, it does not check.
It says whether a thing works, how long it takes and how it looks; not whether it is fun or how it sounds.

## The film crew
`--film=<file> --film-out=<folder>` films shots of the real game for a trailer, frame by frame, from `client/films/<name>.txt`; the shot
language heads `client/scripts/film_crew.gd`, and `docs/world/trailer.md` has the commands and the first trailer's story. One run at a time.
An interior shot that is the first in a run comes out black: film another interior shot before it.

## The arena
`::tele arena` (or `--at=arena`): an empty flat square at x 0..63, y 512..575 (square 0, 8), kept in
`content/maps/0_8.toml`. Nothing is in it until you spawn it. It is a "studio"
look (`client/scripts/area_look.gd`): grey floor and background, neutral light, no sky or effects. Not yet kept out of
release builds (there is no release pipeline; do it when there is one).

## UI gallery
Build `client-ext` first; no server needed. The Jig **UI** tab, then Open stage. To look at every window at once, and keep it open:
`& $env:GODOT --path client res://gallery.tscn` (`-- --theme=second` for the test look); it follows `content/ui` as you save.
Contact sheet of every state: `studio godot gallery --sheet <absolute.png>` (`GALLERY_SHEET_OK`; `--theme=second` in the test look);
`--only=shop` draws only the states with that in their name, about 4 s from an edit to the picture.

## Workbench
Look at a model, character, creature, animation or effect before it is in the game. No server.
`& $env:GODOT --path client res://workbench.tscn` (or open `client/workbench.tscn` and press F6).
- Pick from the list. `W A S D` fly, `E`/`Q` up and down, `Shift` faster. Drag orbits, right-drag moves, scroll zooms, `F` frames. `1` game light (the game's own environment and
  sun), `2` blank grey, `3` silhouette, `4` wireframe (edges coloured by the way their face points), `C` game camera, `P` the player for scale, `G` tiles.
- Copies stands a row or grid of one piece. A set is a file in `client/workbench_sets/`, for pieces that must join or variants
  side by side: `{"items": [{"model": "rail.tscn", "at": [east, south], "turn": 90}]}`. An item can stand `"up"` some metres,
  and a set can open from a chosen spot with `"view": [east, south, yaw, pitch, distance]`.
- Bodies get their clips (pause and scrub) and, for people, what they can wear. The departure effect runs on anything.
- **It reloads by itself**: saving a `.tscn`, `.glb` or set on the bench swaps it in; saving `tools/make_world_models.gd` or a
  `tools/blender/*.py` runs that builder first (`<name>_kit.py` writes to `client/models/drafts/<name>/`, the town kit to
  `client/models/town/`; `BLENDER` overrides
  where Blender is found). A broken file or build leaves the last good model up and says why.
- To put something in front of whoever is at the bench, write its path (as under `models/`, or a set's file name) into
  `client/workbench_sets/show.txt` (git-ignored).
- A set with `"look": "night"` and `"lights": [[east, up, south, "#colour", energy, range], ...]` is shown after dark, lit only by
  them. `-- --set=<name.json> [--view=east,south,yaw,pitch,distance] [--up=m] [--shot=<absolute.png>] [--after=<s>]` opens or photographs it
  (`--after` waits longer before the photo, for a set with many models; yaw 0 looks north). A set with a `"walk"` entry
  lets you walk around in it (`client/scripts/workbench/walk.gd`).
- Check: `studio godot workbench` (`WORKBENCH_OK`).

## Jig Trace tab
Start the game from the editor (F5), then the Jig **Trace** tab: Stages (`::trace stages`), Capture (`::trace capture`),
Inspect my tile, and a line for any other command. The server's answer shows in Output (Copy puts it on the clipboard); the
last `::inspect` answer stays in Last inspect. Captures lists `repro/*.json` (the game's folder is `client/repro`) with ticks
and inputs; Replay runs `studio replay` and says whether the world came out the same. Standalone games are not reachable
(ADR 0026). `studio godot ui-live` checks the link against a real session.

## Raw Godot runs (what `studio godot` and CI run)
All print a marker on success. Build `client-ext` (and `server` for the net and world ones) first; the server path is
relative to `client/`. Prefer `studio godot <mode>`, which also enforces a time limit.
| Mode | Raw run | Marker |
|---|---|---|
| `scripts` | `... --headless --path client -s res://tools/check_scripts.gd` | `SCRIPTS_OK` |
| `smoke` | `... --headless --path client -- --quit-after-smoke` | `EXT_OK:<name>` |
| `net` | `... --headless --path client -- --quit-after-net-smoke --server=../target/debug/server.exe` | `NET_OK`, `PERSIST_OK` |
| `world` | `... --headless --path client -- --quit-after-world-smoke --server=...` (`--group=1` to `3` or `--only=shopping` for a part; `studio` runs the groups side by side) | `WORLD_OK` |
| `login` / `ui` / `gallery` / `workbench` | `... --headless --path client -- --quit-after-<mode>-smoke` | `LOGIN_OK` / `UI_OK` / `GALLERY_OK` / `WORKBENCH_OK` |
| `jig` | `... --headless --path client -s res://addons/jig/model_test.gd` | `JIG_TEST_OK` |
| `maps` | `... --headless --path client -s res://addons/map_export/cli.gd` | `MAPS_OK` |
| `plugin` / `ui-live` | `... --headless --path client --editor -- --quit-after-jig-smoke` / `--quit-after-jig-live-smoke` | `JIG_PLUGIN_OK` / `JIG_LIVE_OK` |

## Maps and art
- Maps are TOML in `content/maps/`, one per map square; they are the source (no Godot scenes; format: `../design/maps.md`).
  `studio godot maps` checks that models fit their footprints and squares stay under the light and triangle limits.
  `studio world-doctor` and `content-check --layout` check reachability and layout (`commands.md`).
- Area templates: `client/areas/templates/<name>.json` (logic in `client/addons/map_export/palette/templates.gd`). Nothing
  stamps them until the in-game editor does (`../plans/2026-12-21-editor-suite.md`).
- After adding third-party textures: `... --headless --path client -s res://tools/stylize_textures.gd`.
- Item art after adding an item: `blender -b --python tools/blender/neon/items.py -- <name>`, import, then
  `... --path client -s res://tools/render_item_icons.gd` (opens a window), then `... --headless --path client --import`.
