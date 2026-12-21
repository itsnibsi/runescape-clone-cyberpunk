# Maps

The world is `content/maps/<sx>_<sy>.toml`, one file per 64x64 map square and level (see Levels). **Those files are the
source**: the server and the game client read them, and nothing generates them. (Until 2026-12-21 they were exported from Godot
area scenes; the scenes, the exporter and the palette dock were retired for the in-game editor, `plans/2026-12-21-editor-1-spine.md`.)


## The landscape
Everything above ground is one landscape, x -64..575 by y -64..127 (30 squares plus the junction's), written by
`client/tools/make_world.gd`. It draws the world, not the squares: biomes are noise-warped blobs around anchor points,
the road, old road, trail, canal, rail line and eastern river are paths that cross scene borders, places (camp,
scrapyards, cokeworks, highway, streets, Pleasant Acres, clubhouse, end of the road, a power line) are stamped on top,
and scenery density follows the biome and a grove noise. It was cut into areas:
`rust_belt/outskirts` (x -64..191), `wasteland`, `cokeworks` (coke slag is level 15 Salvaging), then
`cul_de_sacs/dead_highway`, `outer_streets`, `pleasant_acres` and `end_of_road` (a washed-out channel closes it). The
junction town (x 0..95, y 0..63) is hand-built.

The canal is crossed by five footbridges (x -32, 37, 128, 226 and 300) and by the highway: a deck is ordinary
concrete ground painted over the water, with `object.bridge_rail` walls along its sides.

The market town's first street is in `outskirts` (x 104..181, y 11..43, under its `Market` node; `::tele market`), joined to the junction by the houses along its east road (`junction`'s `StationEnd` node, x 59..106).

The maps are the source of truth; edit them in the in-game editor once it exists (piece 1 of the editor suite).

Off the ground level: the rail yard (level -1, a manhole in the wasteland leads down; slag rats, and the
Shunter in the far chamber) and the clubhouse in Pleasant Acres, whose archive is on level 1. The level crossing quest
(`content/scripts/server/quests/crossing.luau`) runs through both.

The game joins every square into one world and builds the squares around you as you walk.


## Editing the world
Edit `content/maps/*.toml` in the in-game editor (planned: `docs/plans/2026-12-21-editor-1-spine.md`). Until then only small
hand edits, then `cargo run -p content-check`. Object and NPC keys must exist in the content data. A **loose** object keeps
its owning tile plus `nudge` (cm), `yaw` (degrees) and `scale` (percent), which only the client reads (`too_loose` in
`shared/src/map.rs` says how far). Pieces kept as reusable arrangements live in `client/areas/templates/*.json`
(`addons/map_export/palette/templates.gd`). `cargo run -p content-check` and `godot ... -s res://addons/map_export/cli.gd`
(models fit their footprints, squares stay under the light and triangle limits) are the checks.

The CI smoke tests walk 3 tiles east and then 3 north from the player start, so keep that clear.

## Size
A person is 1.86 m and a tile is about a metre; build props to that (a door 2.3 m, a house 6 x 6 tiles, a goods wagon
7 x 2). A footprint is `width` x `length` in the definition, up to 255 each, and may reach into the next map square.
It blocks as a solid rectangle: for something you walk into or around the inside of, build it from walls.

## A new piece
1. Put the model (`.tscn`, `.glb` or `.gltf`) in `client/models/`. Its origin is the middle of the **anchor tile**; a
   bigger footprint extends east (+x) and north (-z). A wall stands on the north edge of the anchor.
2. Add an `[object.*]` entry in `content/data/` with `model`, and `category`, `width`, `length`, `shape` as needed.
   Leave out `name` and `examine` for pure scenery.
3. `cargo run -p content-check -- --write`, then **Reload catalogue** in the dock.

`cli.gd -- --check` fails on a missing model, or one reaching more than a quarter tile past its footprint. It also fails a map square over the renderer's budget (lights, triangles, objects; limits and why in `square_check.gd`; add `--report` for every square's numbers). In the game a
missing model shows as a magenta box. Models that build their meshes in a script (trees, grass tufts) are not
bounds-checked: their canopies overhang on purpose. Parts more than 5 m up may overhang too (pylon wires).

## Town kit
The market town's houses, stalls, lamp and string lights (`object.market_*`), and the coke works' ovens, chimney, shed and water tower, are generated: `tools/blender/town_kit.py`
writes each model and the `.tscn` that stands it in its footprint with its lights (the command is in its docstring). A
house faces south unturned. Change a size there and change the footprint in `content/data/objects/market.toml` with it.
They share `client/models/town/town.gdshader`: vertex colours, and the same near-camera fade as the trees.

Clutter and ground dressing (crates, sacks, paving, weeds...) are at the end of `town_kit.py`: bare `.glb` files with no
script, no name and `blocks_walk = false`, so a square draws all of one kind in a batch, which makes them nearly free.
Puddles and pools of lamplight are a shader on a quad (`puddle.tscn`, `light_pool.tscn`). Prefer a pool to a real light:
real lights are what costs.

## Grey-boxing, and buildings at an angle
A blocking building may only turn a few degrees, so a crooked one is two things: a model with `blocks_walk = false`, placed
loose at whatever angle it likes, and invisible `object.grey_block` pieces on the tiles it fills. A new layout is walked
first as plain shapes (`object.grey_*`, `client/models/grey/`), before any art is made.

Tests and scenarios find people and objects by content key (`server/src/find.rs`; in a scenario `at = "npc.dockhand_mara"`),
not by coordinates, so a town can be rebuilt without rewriting them.

## The full-size Line
In Brakeman's Cross the rails are invisible `object.line_rail` tiles (the tram runs on them), drawn by `object.line_track` pieces
eight tiles long, with `object.line_block` along the track so it is crossed only at `object.line_crossing`. A crossing needs the
ground under it raised 0.5 m with ramps. Models: `client/models/line/`, built by `tools/blender/line_kit.py`.
An underpass (`object.line_underpass`, model `cross/underpass`, built by `cross_kit.py`) is one non-blocking tile on the
crest of an embankment, drawn 3.5 m deep over a road cut through it, because a model over more than one tile must stand
on level ground; the cliffs of the cut do its blocking (`docs/plans/2026-12-20-underpass.md`). On the ramps the track is
`object.line_track_tile`, `_up1` and `_up2`, one-tile pieces that rise 0, 1 or 2 steps (0.25 m) eastward, a falling tile
being a rising one turned half way round; the culvert carries its own rails, and `TramCar.bed_at` lifts the car to match.

## Street tech
Every area has some: public terminals (Read: notices that change with where you are, including where things are),
vending machines (Buy: a ration bar, 8 Scrip), advertising screens, relay masts, camera poles, line cabinets, solar
panels and downed drones. The scripts are `content/scripts/server/objects/street_tech.luau`. Courier drones and the City's
air traffic move overhead (`client/scripts/horizon.gd`). Which layer a prop is (dead, repaired or functioning) and how
it lights is `../world/art-direction.md`: most street tech is repaired or dead; a working cyan thing is rare.

## District data
A district is a dense piece of the world drawn from one JSON file, `client/models/<name>/district.json` (made by a
generator, never edited by hand), drawn by `client/scripts/district/district.gd` while the player is within 90 tiles of
it (freed beyond 130). It is looks and sound only: what blocks, who stands where and what can be used is in the map
squares. Keys: `west`, `north`, `size`, `origin` (its tiles and where its metres start), `arrival` (the tile you walk
in from, for the placement test), `items` (a model or one named node of a kit, `at` in metres, `up`, `turn`), `lights`,
`vehicles` (the folder of its moving models) and `preload` (those it uses), `sound_dir` and `sounds`, and `life`, which
starts one part per key: `routes` + `signals` + `posts` (`traffic.gd`), `loops` (`rail.gd`), `sky` (`sky_lanes.gd`),
`steam` and `rain` (`particles.gd`), `sounds` (`ambient_sound.gd`). Each part's own comment says its fields.

## Placement and budgets
- **Placement** (`server/tests/placement.rs`, run by `studio check`): from each district's `arrival`, every NPC can be
  walked to, every object with a menu has a tile to be used from, every prop and signal post stands on a blocked tile
  (nobody walks through a bench) and no two props stand in each other. Add a rule there when a placement bug is found.
- **Server**: the tick stays under 50 ms (`server/tests/tick_budget.rs` asserts it in release builds). Release, with all
  of the City's people: mean 0.4 to 0.7 ms, worst 5 ms. Debug builds spike to 30 to 50 ms on every beat, when the NPCs
  all choose a walk: not a budget miss, but it is what the logs of a debug server show.
- **Client**: 60 fps on a mid-range card. Measured on a GTX 1070 at the default camera (debug build, `[perf]` lines):
  gate 82 fps, Procession 70, arcade street 74, a court 70, the Spire's foot 74; 870 to 1,400 draw calls. Looking up
  between the towers (zoomed right in, the sky traffic in view) measured 57 to 63. Debug builds print a `[perf]` line
  every 4 s and a `[hitch]` line when a part of a frame takes over 100 ms.

## Drawing cost
The client draws a square's props as cheaply as their model allows (`map_view.gd`, once per kind when the model loads):
- A model that is only meshes, with no name, nothing to clear and not a wall (a tuft, a bush, a boulder), is drawn with one
  `MultiMesh` for every one of them on a square, so a thousand tufts are a handful of draws.
- A named, clickable model of several parts (a rail, a cargo stack) is merged into one mesh with a surface a material; it
  keeps its own node, so click, examine and cutaway work as before.
- A model with a script, animation or light, or a surface override, is placed as it is. Build props that should stay cheap from
  plain meshes and shared materials.
- Props under 0.7 m cast no shadow, and ground and water never do.
Every kind of object has its model loaded in idle frames after login (3 to 12 ms each, so never in an arrival frame).
`studio godot route` lists draw calls, batches and the heaviest models per stop.

## Look
Stylised rather than realistic: modest shapes, small flattened textures (`client/tools/stylize_textures.gd`, run after
adding third-party art). After sundown: dim blue dusk, with the sodium yard lamps as the main light and the rare cyan of
something still working; amber is the human layer, cyan the functioning one (`../world/art-direction.md`). Fires and burn barrels smoke and waver
(`client/scripts/flicker.gd`); a few lamps waver now and then.

Scenery does not fade to show the player: you turn the camera (the user's call). Trees and town pieces dissolve only
within a couple of metres of the lens (`client/models/near_fade.gdshaderinc`); their shadows stay whole.

Graphics quality is a set of effects with levels and four presets (`client/scripts/quality.gd`, Settings > Graphics; `F10`
flips to Ultra). Measured one at a time against High on a GTX 1070, 1080p, market street in the rain, 8.3 ms a frame
(2026-12-16). Re-measure before moving an effect into a preset.

| Effect | Extra ms a frame | Effect | Extra ms a frame |
|---|---|---|---|
| Soft sun shadows | 7.7 | Anti-aliasing 2x or 4x | 0.4 |
| Lamp shadows, many (14) | 3.6 | Reflective puddles | 0.2 |
| Bounced light | 3.3 | Light in the air | 0.1 |
| Lamp shadows, few (4) | 1.2 | Bloom, film colours, occlusion | under the noise (about 1) |

All of Ultra together: 17 ms (59 fps).

## Horizon and sky
`sky.gdshader` is the sky (afterglow band, stars, moon, slow clouds); below the horizon it is the horizon colour, and the
fog uses the same colour (`Horizon.HORIZON`), so far land fades into the sky with no edge. `horizon.gd` follows the
camera target and holds what lies beyond the map: two rings of hills with a tree line, a megacity skyline due east
(`CITY_CENTRE`; the rail line leads to it) with flickering windows (`far_lights.gdshader`) and a dome of light, six bats
and drifting embers. These materials set `disable_fog` and give vertex colours as sRGB, which matters: left linear they
come out far too light. The flat `_backdrop` plane under everything is 2 400 wide and follows the player. Mist on the
canal was tried and dropped: it showed square seams against the water meshes.

## Shores
Water is one transparent mesh per square (`MapView._water`, `water.gdshader`) over the water tiles and the land tiles
touching them, plus a shore mask: one texel a tile, 3 tiles past the square on every side, read from the neighbouring
squares so a join has no seam (where there is no map, the edge of the square is not a shore). The shader measures the
distance to the nearest tile of the other kind, roughens it with noise and a slow lap, and draws shallows, a thin broken
foam line and a damp film that thins out over about half a tile of bank. Nothing about it reaches the server; the tile
grid still decides where you can walk.

## Rules
- Quarter turns only, counter-clockwise, about the anchor. A wall goes north, west, south, east.
- A tile with no ground is outside the map. Water blocks walking.
- What blocks comes from the definition (`shape`, `blocks_walk`, `blocks_projectiles`), never from the model.
- Two areas may share a map square but not a tile of ground.

## Client and server agreement
At login the server sends a fingerprint of its maps and object and NPC definitions; a client with another one refuses to join.
The client draws the map square the player is in and its eight neighbours, and builds the ring beyond ahead of time, a
little each frame (ADR 0017). Walking into a new square, the ones that come into view are added one a frame and the ones
left behind freed one a frame; after a teleport everything near is there at once. A headless walk across the landscape
measured a worst frame of 20 ms (2026-12-10).

## Levels
A tile has a level (`plane` in code): 0 is the ground, upper floors count up, below ground counts down, with no cap. Each
level of a map square is its own file: `<sx>_<sy>.toml` for the ground, `<sx>_<sy>.L<level>.toml` for any other (with
`level` in its `square` line). Collision, paths, reach and sight never cross levels; stairs, ladders and the like move a
player from one to another (`docs/design/scripting.md`).

- An area **below ground** (a cellar, a tunnel, a dungeon spanning several squares) is its own area scene with `plane`
  set on its root. Its x and y are those of the ground above it, so a cellar sits under its house.
- An **upper floor** goes inside the area it belongs to, under a `map_level.gd` node raised by whole storeys of 3 m.
- The player spawn is always on the ground level.
- **Between levels** (category `levels` in the palette): a `ladder_down` hatch over a `ladder_up` on the level below
  (same tile, same turn), or a `manhole` over a `ladder_up`; `stairs_up` (2 x 3, climbing north when unturned) with
  `stairs_down` at the same anchor and turn on the level above. You arrive in front of a ladder and past the top or at
  the foot of stairs, so keep those tiles clear. Models: `client/tools/make_world_models.gd`.
- In the game, the client draws the player's level at its storey height and, above ground, the levels under it too, so
  an upper floor looks out over the street; below ground it draws only the player's level, with no sky or horizon and a
  close, dark haze (`world_view.gd` `_set_plane`). Only things on the player's own level can be clicked.

## Indoors
When walls stand on at least three sides of the player (within 12 tiles), the room's walls on the camera's side are
lowered to a kerb and raised again outside (`client/scripts/cutaway.gd`, presentation only).

## Not yet
Cliff faces and banks (terrain part 3), decks over and under (part 4), roofs that hide when you go in, doors, instances, downloading maps from a server, draw batching, piece thumbnails.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### World representation
- **Tile grid.** `TILE_SIZE` is a constant; pick it so a standard humanoid occupies one tile, and document it.
- **Planes.** Each region has 4 height planes (0–3), which suits stacked city levels, plus **instances** for
  interiors, dungeons and quest scenes.
- **Map squares and chunks.** 64×64-tile map squares made of 8×8 chunks for streaming and interest
  management.
- **Collision flags per tile** (walls by direction, blocked, projectile-blocking, water and so on). Pathfinding
  is BFS/A* on the tile grid with RS-style semantics: walking is 1 tile per beat, running 2 tiles per beat,
  and the route goes to the nearest reachable tile when the target is blocked.
- **Areas are built in the in-game editor** and saved as TOML: object placements with IDs and rotations, NPC spawns and
  ground. `shared::map` derives walkability and collision flags from them.

## Heights
Ground-level squares may carry `[heights] rows`, 64 rows of 64 whole numbers, north to south like the ground: the
height of each tile's south-west corner in quarter metres (missing means flat; a square's north and east edges come
from its neighbours). Each tile is two triangles split north-west to south-east.
- A tile whose corners differ by more than 4 steps (1 m) is blocked: that is a cliff.
- Water must be at height 0. Walls and objects larger than a tile need level ground; single-tile things stand at the
  height of the tile's middle.
- Authoring: `map_hill.gd` nodes on a tile corner. `mode` `raise` adds `height` metres (negative digs; hills add up),
  `flatten` pulls the ground to `height`, `ramp` runs from `height` to `end_height` going `along` east or north.
  A circle is `radius` and `top`; setting `size` makes a rectangle from the node east and north, fading over `skirt`
  tiles (0 leaves a cliff). Flatten and ramp are applied after every hill, in scene order (area files sorted by path).
- `make_world.gd` places the relief last: rolling ground by biome, a few crags and the quarry (x 236..264, y -57..-45),
  keeping water and its banks, roads, the line, concrete, anything large or walled, people, Pleasant Acres, the camp and
  the map's rim level.
- Upper floors stand on top of the ground's height; below ground is flat.

## Size
A person is 1.86 m and a tile is about a metre; build props to that (a door 2.3 m, a house 6 x 6 tiles, a goods wagon
7 x 2). A footprint is `width` x `length` in the definition, up to 255 each, and may reach into the next map square.
It blocks as a solid rectangle: for something you walk into or around the inside of, build it from walls.

## A new piece
1. Put the model (`.tscn`, `.glb` or `.gltf`) in `client/models/`. Its origin is the middle of the **anchor tile**; a
   bigger footprint extends east (+x) and north (-z). A wall stands on the north edge of the anchor.
2. Add an `[object.*]` entry in `content/data/` with `model`, and `category`, `width`, `length`, `shape` as needed.
   Leave out `name` and `examine` for pure scenery.
3. `cargo run -p content-check -- --write`, then **Reload catalogue** in the dock.

`cli.gd -- --check` fails on a missing model, or one reaching more than a quarter tile past its footprint. It also fails a map square over the renderer's budget (lights, triangles, objects; limits and why in `square_check.gd`; add `--report` for every square's numbers). In the game a
missing model shows as a magenta box. Models that build their meshes in a script (trees, grass tufts) are not
bounds-checked: their canopies overhang on purpose. Parts more than 5 m up may overhang too (pylon wires).

## Town kit
The market town's houses, stalls, lamp and string lights (`object.market_*`), and the coke works' ovens, chimney, shed and water tower, are generated: `tools/blender/town_kit.py`
writes each model and the `.tscn` that stands it in its footprint with its lights (the command is in its docstring). A
house faces south unturned. Change a size there and change the footprint in `content/data/objects/market.toml` with it.
They share `client/models/town/town.gdshader`: vertex colours, and the same near-camera fade as the trees.

Clutter and ground dressing (crates, sacks, paving, weeds...) are at the end of `town_kit.py`: bare `.glb` files with no
script, no name and `blocks_walk = false`, so a square draws all of one kind in a batch, which makes them nearly free.
Puddles and pools of lamplight are a shader on a quad (`puddle.tscn`, `light_pool.tscn`). Prefer a pool to a real light:
real lights are what costs.

## Grey-boxing, and buildings at an angle
A blocking building may only turn a few degrees, so a crooked one is two things: a model with `blocks_walk = false`, placed
loose at whatever angle it likes, and invisible `object.grey_block` pieces on the tiles it fills. A new layout is walked
first as plain shapes (`object.grey_*`, `client/models/grey/`), before any art is made.

Tests and scenarios find people and objects by content key (`server/src/find.rs`; in a scenario `at = "npc.dockhand_mara"`),
not by coordinates, so a town can be rebuilt without rewriting them.

## The full-size Line
In Brakeman's Cross the rails are invisible `object.line_rail` tiles (the tram runs on them), drawn by `object.line_track` pieces
eight tiles long, with `object.line_block` along the track so it is crossed only at `object.line_crossing`. A crossing needs the
ground under it raised 0.5 m with ramps. Models: `client/models/line/`, built by `tools/blender/line_kit.py`.
An underpass (`object.line_underpass`, model `cross/underpass`, built by `cross_kit.py`) is one non-blocking tile on the
crest of an embankment, drawn 3.5 m deep over a road cut through it, because a model over more than one tile must stand
on level ground; the cliffs of the cut do its blocking (`docs/plans/2026-12-20-underpass.md`). On the ramps the track is
`object.line_track_tile`, `_up1` and `_up2`, one-tile pieces that rise 0, 1 or 2 steps (0.25 m) eastward, a falling tile
being a rising one turned half way round; the culvert carries its own rails, and `TramCar.bed_at` lifts the car to match.

## Street tech
Every area has some: public terminals (Read: notices that change with where you are, including where things are),
vending machines (Buy: a ration bar, 8 Scrip), advertising screens, relay masts, camera poles, line cabinets, solar
panels and downed drones. The scripts are `content/scripts/server/objects/street_tech.luau`. Courier drones and the City's
air traffic move overhead (`client/scripts/horizon.gd`). Which layer a prop is (dead, repaired or functioning) and how
it lights is `../world/art-direction.md`: most street tech is repaired or dead; a working cyan thing is rare.

## District data
A district is a dense piece of the world drawn from one JSON file, `client/models/<name>/district.json` (made by a
generator, never edited by hand), drawn by `client/scripts/district/district.gd` while the player is within 90 tiles of
it (freed beyond 130). It is looks and sound only: what blocks, who stands where and what can be used is in the map
squares. Keys: `west`, `north`, `size`, `origin` (its tiles and where its metres start), `arrival` (the tile you walk
in from, for the placement test), `items` (a model or one named node of a kit, `at` in metres, `up`, `turn`), `lights`,
`vehicles` (the folder of its moving models) and `preload` (those it uses), `sound_dir` and `sounds`, and `life`, which
starts one part per key: `routes` + `signals` + `posts` (`traffic.gd`), `loops` (`rail.gd`), `sky` (`sky_lanes.gd`),
`steam` and `rain` (`particles.gd`), `sounds` (`ambient_sound.gd`). Each part's own comment says its fields.

## Placement and budgets
- **Placement** (`server/tests/placement.rs`, run by `studio check`): from each district's `arrival`, every NPC can be
  walked to, every object with a menu has a tile to be used from, every prop and signal post stands on a blocked tile
  (nobody walks through a bench) and no two props stand in each other. Add a rule there when a placement bug is found.
- **Server**: the tick stays under 50 ms (`server/tests/tick_budget.rs` asserts it in release builds). Release, with all
  of the City's people: mean 0.4 to 0.7 ms, worst 5 ms. Debug builds spike to 30 to 50 ms on every beat, when the NPCs
  all choose a walk: not a budget miss, but it is what the logs of a debug server show.
- **Client**: 60 fps on a mid-range card. Measured on a GTX 1070 at the default camera (debug build, `[perf]` lines):
  gate 82 fps, Procession 70, arcade street 74, a court 70, the Spire's foot 74; 870 to 1,400 draw calls. Looking up
  between the towers (zoomed right in, the sky traffic in view) measured 57 to 63. Debug builds print a `[perf]` line
  every 4 s and a `[hitch]` line when a part of a frame takes over 100 ms.

## Drawing cost
The client draws a square's props as cheaply as their model allows (`map_view.gd`, once per kind when the model loads):
- A model that is only meshes, with no name, nothing to clear and not a wall (a tuft, a bush, a boulder), is drawn with one
  `MultiMesh` for every one of them on a square, so a thousand tufts are a handful of draws.
- A named, clickable model of several parts (a rail, a cargo stack) is merged into one mesh with a surface a material; it
  keeps its own node, so click, examine and cutaway work as before.
- A model with a script, animation or light, or a surface override, is placed as it is. Build props that should stay cheap from
  plain meshes and shared materials.
- Props under 0.7 m cast no shadow, and ground and water never do.
Every kind of object has its model loaded in idle frames after login (3 to 12 ms each, so never in an arrival frame).
`studio godot route` lists draw calls, batches and the heaviest models per stop.

## Look
Stylised rather than realistic: modest shapes, small flattened textures (`client/tools/stylize_textures.gd`, run after
adding third-party art). After sundown: dim blue dusk, with the sodium yard lamps as the main light and the rare cyan of
something still working; amber is the human layer, cyan the functioning one (`../world/art-direction.md`). Fires and burn barrels smoke and waver
(`client/scripts/flicker.gd`); a few lamps waver now and then.

Scenery does not fade to show the player: you turn the camera (the user's call). Trees and town pieces dissolve only
within a couple of metres of the lens (`client/models/near_fade.gdshaderinc`); their shadows stay whole.

Graphics quality is a set of effects with levels and four presets (`client/scripts/quality.gd`, Settings > Graphics; `F10`
flips to Ultra). Measured one at a time against High on a GTX 1070, 1080p, market street in the rain, 8.3 ms a frame
(2026-12-16). Re-measure before moving an effect into a preset.

| Effect | Extra ms a frame | Effect | Extra ms a frame |
|---|---|---|---|
| Soft sun shadows | 7.7 | Anti-aliasing 2x or 4x | 0.4 |
| Lamp shadows, many (14) | 3.6 | Reflective puddles | 0.2 |
| Bounced light | 3.3 | Light in the air | 0.1 |
| Lamp shadows, few (4) | 1.2 | Bloom, film colours, occlusion | under the noise (about 1) |

All of Ultra together: 17 ms (59 fps).

## Horizon and sky
`sky.gdshader` is the sky (afterglow band, stars, moon, slow clouds); below the horizon it is the horizon colour, and the
fog uses the same colour (`Horizon.HORIZON`), so far land fades into the sky with no edge. `horizon.gd` follows the
camera target and holds what lies beyond the map: two rings of hills with a tree line, a megacity skyline due east
(`CITY_CENTRE`; the rail line leads to it) with flickering windows (`far_lights.gdshader`) and a dome of light, six bats
and drifting embers. These materials set `disable_fog` and give vertex colours as sRGB, which matters: left linear they
come out far too light. The flat `_backdrop` plane under everything is 2 400 wide and follows the player. Mist on the
canal was tried and dropped: it showed square seams against the water meshes.

## Shores
Water is one transparent mesh per square (`MapView._water`, `water.gdshader`) over the water tiles and the land tiles
touching them, plus a shore mask: one texel a tile, 3 tiles past the square on every side, read from the neighbouring
squares so a join has no seam (where there is no map, the edge of the square is not a shore). The shader measures the
distance to the nearest tile of the other kind, roughens it with noise and a slow lap, and draws shallows, a thin broken
foam line and a damp film that thins out over about half a tile of bank. Nothing about it reaches the server; the tile
grid still decides where you can walk.

## Rules
- Quarter turns only, counter-clockwise, about the anchor. A wall goes north, west, south, east.
- A tile with no ground is outside the map. Water blocks walking.
- What blocks comes from the definition (`shape`, `blocks_walk`, `blocks_projectiles`), never from the model.
- Two areas may share a map square but not a tile of ground.

## Client and server agreement
At login the server sends a fingerprint of its maps and object and NPC definitions; a client with another one refuses to join.
The client draws the map square the player is in and its eight neighbours, and builds the ring beyond ahead of time, a
little each frame (ADR 0017). Walking into a new square, the ones that come into view are added one a frame and the ones
left behind freed one a frame; after a teleport everything near is there at once. A headless walk across the landscape
measured a worst frame of 20 ms (2026-12-10).

## Levels
A tile has a level (`plane` in code): 0 is the ground, upper floors count up, below ground counts down, with no cap. Each
level of a map square is its own file: `<sx>_<sy>.toml` for the ground, `<sx>_<sy>.L<level>.toml` for any other (with
`level` in its `square` line). Collision, paths, reach and sight never cross levels; stairs, ladders and the like move a
player from one to another (`docs/design/scripting.md`).

- An area **below ground** (a cellar, a tunnel, a dungeon spanning several squares) is its own area scene with `plane`
  set on its root. Its x and y are those of the ground above it, so a cellar sits under its house.
- An **upper floor** goes inside the area it belongs to, under a `map_level.gd` node raised by whole storeys of 3 m.
- The player spawn is always on the ground level.
- **Between levels** (category `levels` in the palette): a `ladder_down` hatch over a `ladder_up` on the level below
  (same tile, same turn), or a `manhole` over a `ladder_up`; `stairs_up` (2 x 3, climbing north when unturned) with
  `stairs_down` at the same anchor and turn on the level above. You arrive in front of a ladder and past the top or at
  the foot of stairs, so keep those tiles clear. Models: `client/tools/make_world_models.gd`.
- In the game, the client draws the player's level at its storey height and, above ground, the levels under it too, so
  an upper floor looks out over the street; below ground it draws only the player's level, with no sky or horizon and a
  close, dark haze (`world_view.gd` `_set_plane`). Only things on the player's own level can be clicked.

## Indoors
When walls stand on at least three sides of the player (within 12 tiles), the room's walls on the camera's side are
lowered to a kerb and raised again outside (`client/scripts/cutaway.gd`, presentation only).

## Not yet
Cliff faces and banks (terrain part 3), decks over and under (part 4), roofs that hide when you go in, doors, instances, downloading maps from a server, draw batching, piece thumbnails.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### World representation
- **Tile grid.** `TILE_SIZE` is a constant; pick it so a standard humanoid occupies one tile, and document it.
- **Planes.** Each region has 4 height planes (0–3), which suits stacked city levels, plus **instances** for
  interiors, dungeons and quest scenes.
- **Map squares and chunks.** 64×64-tile map squares made of 8×8 chunks for streaming and interest
  management.
- **Collision flags per tile** (walls by direction, blocked, projectile-blocking, water and so on). Pathfinding
  is BFS/A* on the tile grid with RS-style semantics: walking is 1 tile per beat, running 2 tiles per beat,
  and the route goes to the nearest reachable tile when the target is blocked.
- **Areas are built in the in-game editor** and saved as TOML: object placements with IDs and rotations, NPC spawns and
  ground. `shared::map` derives walkability and collision flags from them.

## Heights
Ground-level squares may carry `[heights] rows`, 64 rows of 64 whole numbers, north to south like the ground: the
height of each tile's south-west corner in quarter metres (missing means flat; a square's north and east edges come
from its neighbours). Each tile is two triangles split north-west to south-east.
- A tile whose corners differ by more than 4 steps (1 m) is blocked: that is a cliff.
- Water must be at height 0. Walls and objects larger than a tile need level ground; single-tile things stand at the
  height of the tile's middle.
- Authoring: `map_hill.gd` nodes on a tile corner. `mode` `raise` adds `height` metres (negative digs; hills add up),
  `flatten` pulls the ground to `height`, `ramp` runs from `height` to `end_height` going `along` east or north.
  A circle is `radius` and `top`; setting `size` makes a rectangle from the node east and north, fading over `skirt`
  tiles (0 leaves a cliff). Flatten and ramp are applied after every hill, in scene order (area files sorted by path).
- `make_world.gd` places the relief last: rolling ground by biome, a few crags and the quarry (x 236..264, y -57..-45),
  keeping water and its banks, roads, the line, concrete, anything large or walled, people, Pleasant Acres, the camp and
  the map's rim level.
- Upper floors stand on top of the ground's height; below ground is flat.
