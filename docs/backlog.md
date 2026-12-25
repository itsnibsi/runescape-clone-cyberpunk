# Backlog

Parked work, grouped by area. Add to the right section with a date and who asked; take items out when a plan
picks them up. Later milestones (the Exchange, multiplayer, crews, Construction, Netrunning, other regions) are not
repeated here.

## Code quality and tooling
- 2026-12-23 (Claude): `studio godot world` now and then fails with `Parameter "material" is null` while headless Godot shuts down; it can turn CI red.
- **GDScript loop types** (2026-12-15): 434 `for` loop variables have no static type; type them (a mechanical pass,
  file by file, with `studio godot scripts`), then set `debug/gdscript/warnings/untyped_declaration=2` in
  `project.godot` so CI enforces full static typing.
- **`indexing_slicing`** (87 sites): network, save and content indices audited 2026-12-21 (`docs/tech/cast-audit.md`); the rest
  are fixed-size grids. Leave the lint off.
- `godot --headless --import` segfaulted (exit 139) on Windows with Godot 4.7.2 once; CI tolerates a non-zero exit.
  Investigate only if it gets in the way.
- Per-stage tick timing inside the world (the runner times drain, world and route only).
- Coverage report (`cargo llvm-cov`) as an optional `studio` command, once someone will read it.

## Jig follow-ups (parked 2026-12-14/15, until M3 is done)
- **Watch scenarios play out:** `studio watch <scenario>` and a Watch button start the dev server with the scenario's
  fixture and seed; a server driver plays the steps as real intents at the 100 ms tick. Needs the runner as a
  tick-by-tick stepper, a speed multiplier on `::tick`, and an input-locked client. Start on a fresh server with the
  scenario's seed (the live world's RNG differs from CI).
- **Scenarios tab:** list, run all or one (`studio test --scenarios --json`), a step timeline of a failure, double
  click opens the TOML. The runner should report the failing step's line first.
- **Content Explorer grid view:** List/Grid per kind (Items default to Grid with `client/icons/`); NPCs and objects
  need a cached thumbnail render like `render_item_icons.gd`; `ItemList` icon mode is the cheap way.
- **Quest Lab:** save a run as a scenario file; a fixture editor (levels, items, start stage) and a fuller playtest
  (today it sets the var and teleports); keep the amber "moves seen" arrows between sessions.

## Server, network and accounts
- Tick input record/replay file for deterministic replay of a whole session.
- Views on several threads; batch `Sync` per grid cell (the remaining crowd cost, `performance.md`).
- Pathfinding beyond the slice (worst case ~0.8 ms, `docs/design/pathfinding.md`): smaller window for short targets,
  early exit or jump-point search, before tens of concurrent players.
- Entities larger than 1x1, entity blocking, doors and dynamic collision, projectile line of sight.
- Immediate saves for economically important events once trades and the Exchange exist (`docs/design/persistence.md`).
- Password change and reset, several characters per account, character creation, name changes, account deletion.
- Friends list; a party window (parties are chat commands for now); joining a server without holding the client still meanwhile.
- Client reconnect after a dropped connection.
- Client retry on `AlreadyLoggedIn` right after a logout (the server frees the name one tick later).
- Login takes ~7 s from F5 (user playtest 2026-12-08): server start and connect 5.5 s, map build 1 s; the same start
  is ~0.1 s from the command line. Cause unknown; starting the server before Play is one option.

## Scripting
- **Client scripting** (the user's wish): interface behaviour in Luau with an API like the server's. GDScript until then.
- **Server scripting** (the user's aim, 2026-12-08): most content scriptable, core systems built in. Take each up when
  content needs it: shops (stock, prices, restock), banks (fees, refusals), item-on-item and special uses, objects
  (search, doors, levers), areas and time (entering, events, schedules), NPC routines and special attacks, skill
  random events and depletion, death, respawn and travel.

## World, maps and travel
- Streaming: a 3x3 ring of square scenes around the player with `load_threaded_request` and hysteresis; budgets in
  `map_export -- --check` (triangles, draw calls, lights per square); `visibility_range` and fog at the edge.
- From git history: far landmarks at their true positions (replacing the skyline ring in `horizon.gd`),
  region data with names shown on entry, a biome brush in the palette dock, faction reputation as a word, PvP inside
  the Cordon behind one switch.
- Market town: `::plan` still flags one sign facing a wall (the west-street sign at 127, 34). Lamps and stalls were rearranged 2026-12-20 and no longer flag. (2026-12-16, rechecked 2026-12-20)
- Round off terrain edges (shorelines, paths, grass into dirt) instead of stair-stepped tiles: diagonals at least, or smooth curves. Likely drawing only, with the tiles staying square for walking and clicking. Nice to have. (2026-12-16, user)
- Terrain height parts 3 and 4: cliff faces, bank dressing, bridges to walk under (`done/2026-12-10-terrain-height.md`).
- Maps: downloading squares from a server, piece thumbnails in the palette, an editor outside Godot.
- Trams (2026-12-13): a trip skip; sounds, a fare (with the Exchange), shared scheduled trams for multiplayer; read the
  rails from the map when a second line exists (today a constant in `tram_fleet.gd`).
- More Pleasant Acres quests, with XP rewards: a separate plan.

## Gameplay
- Run energy: the user is unsure it should exist (run is on by default since 2026-12-09). Keep, drop, or tie to
  something else; decide with the world map.
- Combat, left out of part 4: a scripted special attack, incursions, the combat triangle, a ranged style choice,
  recovering nails, creatures that shoot.
- **Implants and their charge bar** (user, 2026-12-15): the charge bar shows only with an implant fitted, which reads as a
  missing bar on a fresh character. The user wonders whether implants should be replaced by something else, maybe another
  combat style (today: melee styles Attack/Strength/Defence/Controlled, plus Ranged; implants give Clamp and drain charge).
  Not decided: a design call for the user, with the combat triangle (below) in mind.
- **Freeze before the departure on later jumps** (user, 2026-12-16, `::jump`): the first jump is smooth; on following ones the game
  freezes at the origin before the dissolve starts (the arrival dissolve shows fine). Suspects: `prepare` reading nine squares' data and
  starting jobs in the `departing` frame, first-use of the scan-line shader, or the origin's squares being freed. Profile with
  `studio godot route` (a jump stop) before guessing.
- Bank: tabs (left out on the user's call), placeholders, noted items, gear presets.
- A maximum length for content names, checked by `content-check` (raised by the user; number not decided).
- The make window needs a rework once there are more recipes (the user's call to wait).

## Interface
- XP floaters and the XP ring in the UI gallery: drawn over the 3D view by `world_view.gd`, so they need a camera
  stand-in (decision log 2026-12-15). Checked in play and the dev screenshot meanwhile.
- Rethink the window system, including hiding and bringing back windows; named layout presets; the default layout.
- Settings (the user wants "a comprehensive settings screen"; full screen, vsync, frame cap, sun shadows on or off and camera turn speed are in): shadow quality,
  interface scale (panels and world text together), camera zoom and turn speed, colour-blind palettes, chat, sound.
- Client-side prediction beyond inventory drags where it makes sense (user's ask): drop, pick up, run toggle, chat,
  later equipping and banking. The server's answer must always be able to correct it.
- Real cursor pictures (today the pointer's four pictures are drawn in code, `cursors.gd`); Kenney's CC0 Cursor Pack, downloaded by hand
  (`done/2026-12-11-cursors-and-dev-tools.md`).
- Menus on other players; tighter click shapes than a box per model; doors (options on wall pieces).
- Minimap: ground textures.
- Chat: private, crew and trade channels, filter tabs, friends and ignore, history across logins, word filtering.
- A dev console (see the Trace Deck plan).
- Staged new-player interface: start with minimap, chat, ability bar and a ribbon; story beats add the rest (needs a
  saved "unlocked windows" var). See `done/2026-12-14-interface-rs3-blend.md`.
- Quest page header and requirements with ticks (needs the data in the quest TOML, now present); a "show me" quest
  pointer (needs the world map); card sounds once there is audio; per-region card styles after each region's tone.
- From the 2026-12-08 playtest: shop and bank panels wider than tall (bank resizable later); ground item names centred as seen
  from the camera; the dialogue window movable (it already steps aside for Messages).
- Not scheduled: death screen, friends and trading, accessibility, XP tracker, loading screens.

## Art, look and performance
- **Art-direction phases after the pilot** (2026-12-20, git history; the market town pilot comes
  first):
  - The salvage-tech prop kit (20-30 props: generator, transformer, battery, pole, junction box, terminal, vending,
    antenna, container, camera, pipe, holographic sign).
  - Character silhouettes for the six families, faction uniforms and low-grade augmentations on ordinary NPCs.
  - The recovered-OS interface skin (layout unchanged).
  - Faction territory dressing and the environmental-story vignettes.
  - Per-district ambience and audio.
  - Map overlays (power, signal, faction control, hazards) unlocked by exploration.
  - Connecting the look to progression: settlement power, cybernetics, salvage loops.
- (2026-12-16, user) **Ballast ends for the Line**, skipped for now because the track will run on into later regions. Plan for
  when a track really stops (a siding, a buffer stop, the edge of the map): one grey end tile in `tools/blender/line_kit.py`
  where the bank tapers to the ground over a tile, the last sleepers sink into it and the rails are cut unevenly; judged on the
  workbench joined to `track`, then materials, then a west-facing copy by rotation. The tunnel mouth needs none.
- (2026-12-16, user) Day and night cycle. With it, revisit the colour grade: the towns read a bit too orange, maybe only because it is always just after sunset. Don't tune the orange before there is daylight to compare against.
- Rendering: measured 2026-12-23 in `docs/tech/performance.md` > The client: the cost is a pixel's, not geometry.
- Baked lighting for fixed lamps if shadows cost too much (editor lightmaps fit poorly: moving sun, runtime assembly).
- Look: drifting dust or smoke, clouds, more tree variants.
- Characters: customisation at creation and later; more builds from the Quaternius packs; action animations (talk,
  salvage, combat) from the pack's clips; gear made to fit our models, body and legs first (user's ask).
- Ambient chatter was built and removed on the user's call (repetitive); commit `ed800e5` has it if a rarer form is wanted.

## Noticed while placing models
- `studio check --changed` fails on taplo while a worktree exists under `.claude/worktrees/`: taplo formats-checks the
  files in it. Exclude that folder in `taplo.toml`.

- A slumped cargo stack (east pallets rotted, stack gone down with them, tarp in strips) as a rare one at the end of a
  row. It was option A when the oldest cargo was picked.

## Text
- Localization: every player-facing string (content TOML, Luau, GDScript, server messages) needs a key and a table
  before a second language. Decide the scheme before the next big text pass.

## Tools
- Trace tab replay is a pass or fail line. Wanted: step through a replayed capture interactively, or watch it in a dummy game view (user, 2026-12-15).
- Quest skill requirements are free text in `requires`, so the Simulation Lab parses "<Skill> <level>" out of it (2026-12-15, Sim Lab step 4). A structured `skill_requires` field the server also checks would make that exact.
- Left out when the Jig plans were closed "for now" (2026-12-15):
  - Simulation Lab: ability bar and adrenaline in the Combat Lab (needs seeded combat runs through `TestWorld`); the Jig `Sim`
    tab; tools and the supplier skill's own level in material chains; rolled burns in `verify`.
  - UI Atlas: ItemSlot, ListRow and TabGroup widgets (when a second panel needs one); GdUnit4 spike and snapshot tests;
    inspector click-to-pin and per-overlay diagnostics.
  - Trace Deck: tick/beat timeline with spans and correlation ids; command families; stepping through a replay.
  - Dev tools: `::cam`, `::time`, `::kit` (`dev/kits.toml`); keeping `arena` and the dev commands out of release builds
    (needs a release pipeline); `::quest` (`::var` does it); marks are a dev file, so a repro that uses `::tele <mark>`
    does not replay on another machine.

- 2026-12-16 (seen by Claude) `studio godot world` failed once with "no 'meta' values with the key 'text'" (`message_box.gd` or `notice.gd`) and passed on rerun: an intermittent popup bug, not looked into.

## Noticed while modelling Brakeman's Cross (2026-12-16)
- The Line underpass model is still to make.

- Layout lint findings (`content-check --layout`, 2026-12-20): Cokeworks (x 380 to 440) has 1 lamp and Pleasant Acres (x 440 to 520)
  4 lamps for the whole town: light them in their blueprint steps, not before. The derailed wagon at (560,45) has one of its 7 tiles
  over the river edge; move it a tile west or leave it as the wreck going in. One-tile corridors 5 to 8 long exist in the market
  block (97,36), (144,36), (122,36), (119,18): decide whether they are alleys or gaps.

- Market redesign inputs (2026-12-20): the north row of market houses backs to within about 1 m of the Line (a real town keeps a fenced setback); the pilot scene git history is older than the City prototype (git history) and can go once that look is accepted.
- Rail grades (`content-check --layout`, 2026-12-20): the underpass ramps climb 3.5 m in 12 m (west, about 29 %) and 9 m (east, about 39 %, hard against the river bridge); a tram manages about 10 %. Fix in the redesign: lengthen the ramps to 35 m or lower the road into a deeper cut. Also two short bumps at (18..24, 46).

## Found by review, 2026-12-22
Reported from reading the code; reproduce before fixing.

**Easy to build on (do in this order; none changes behaviour):** one exhaustive `match` for client messages
(`server/src/world/input.rs`); `::` commands out of `items.rs`; drop the unsent `Hit` and `DialogueOptions` messages;
world tests under `world/tests/`; after cut 6, script requests grouped by who answers them and `script/mod.rs` split.
Ship tests that pin the shipped map and recipes (`world/scene.rs`), so that adding content does not break them.
Split `client/scripts/world_view.gd` (events, then overlays, then UI building).

**Faults:** a run past 100 requests ends with no log; a new event is dropped while the owner has a waiting run of that
kind; `deal:npc.*` and `eat:npc.*` load but never fire; the level-up card is
raised by parsing chat text (`ui/banner.gd`); the gear tooltip treats a missing speed as 0; `studio check --changed`
skips `tools/sim`.

**Player-facing:** many items share a bag icon; hovering a salvage pile says nothing of level or tool; some wearable gear
has no effect; rag, empty tin and bone have no use; several market people cannot be talked to; some verbs have no cursor.

**Unused files:** 42 under `client/models` (grey blocks, blockout, old world models), 7.4 MB; waiting on the user.

## From Claude's playtest, 2026-12-22
- Roofs and awnings that hide the player: named things over 5 m fade now (`MapView.step_aside`), lower or unnamed ones do not.
- Less neon and another light in the farms and on the wild roads; needs the user's eye.

## Excavation, after the first sites (2026-12-24)
- Puzzles that open closed parts of a dig site, research, and lasting powers bought with finds. After collections, if digging is liked.
- **A use for carried weight** (2026-12-24): it only made running cost more, and running is free now. Perhaps drones, carts or pack upgrades.

## Active combat, after the first pass (2026-12-24)
- A wide blow of an ordinary creature hits only whom it is meant for; only the Superintendent's strike everybody on the mark (`all` in a tell).
- Creatures that shoot, combos, aimed weapons, the combat triangle, fights between players.

## Running a realm, later (2026-12-25)
- Password reset, appeals, a web page for operators, filters on words, spotting bots, Postgres.
- Messages kept through a reconnect (they start empty now).

## Group play, after the first boss (2026-12-25)
- Finding a group for you, roles and healing, harder versions, lockouts, rolling for loot, raids, more bosses.
- Instances whose objects are their own in each copy (doors that open, things used up; ADR 0039).

## The Exchange, after the first version (2026-12-24)
- Price graphs, clerks in other places, collecting into the bank, traders run by the server, Postgres.
- **Selling from the bank**, or noted items: most materials do not stack, so an offer of them holds at most a pack's worth.
- A search box in the window finds names only; no categories.
- One generic container message in the protocol for bank, shop and inventory (rework, cut 8): when a script needs to show a container the engine has no message for.

## Overhead mode, if it wins (2026-12-25)
- Aimed shots that can miss, holding the left button to run, gamepad, larger packs of creatures, roofs made to be seen from above.
