# Building the world

How a small team builds `world-map.md` without drowning. The frame was settled with the user on 2026-12-09 (decisions
below); names stay working names until each region is built. Nothing here belongs to Milestone 1 except where it says so;
the rest is recorded in `docs/backlog.md`.

## Hand built and scattered
- **Hand built** (about one square in five): towns and villages, stations, dungeons, quest sites, landmarks, and the
  roads and rails between them. Built in Godot area scenes as now (`docs/design/maps.md`). Every place is planned with
  its three technology layers and its landmark (`art-direction.md`): the farm's hydroponics and old fields, the
  station's working signal and dead loco, the settlement's substation.
- **Seeded scatter** (the rest): the land between hubs. A **biome brush** in the map palette dock fills a rectangle of
  an area scene from a preset (ground mix, plant and clutter lists, densities, clearings to keep, paths to keep clear),
  with a seed, as ordinary nodes the designer then edits by hand. The outskirts around the junction were made this way
  once by script; the brush makes it a tool with presets: rust belt, field, forest, highway forest, suburb, salt
  marsh, drowned forest, dust plain, quarantine.
- One **area scene per region part** (about 4 x 4 squares each), so scenes stay small enough to open quickly and two
  people rarely edit the same one. The exporter already refuses overlaps.

## Regions in data
`content/data/regions.toml`, one entry per region: `key` (`region.rust_belt`), display `name`, a list of square
rectangles, `levels = [1, 20]`, `music`, `ambience`, `sky` (a preset for `sky.gdshader` and fog: the afterglow colour,
haze, clouds), `weather` (later) and the safe and PvP **zones** inside it (today `content/zones.toml` holds those; they
would move here). The client shows the region's name when you enter it, and the server uses the level band for
spawns, death and messaging. Far landmarks: `content/data/landmarks.toml` (`travel.md`).

## Technical needs, in order
1. **Square streaming** (`docs/backlog.md`): the client already builds only the 3 x 3 squares around the player, but on
   the main thread, and it reads every square's data at start; build them on a thread and read data on demand.
2. **Per-square budgets** in `map_export -- --check` (objects, triangles, lights), so scattered land cannot quietly
   ruin the frame rate. Today's outskirts run about 5-10 ms a frame with ~4 000 objects in 12 squares.
3. **Far landmarks** drawn at their true bearing and distance, replaced by real geometry once streamed in.
4. **Levels and pockets** (`world-map.md`): uncapped levels above and below the surface, pockets of any size, and
   stairs, ladders, shafts and lifts between levels.
5. **The Line trams**: self-driving cars on rail tiles between stops, which the server moves like a fast walk along the track.
6. **Region data** as above.

## Milestone order
| # | What | Proves |
|---|---|---|
| 1 | **The junction slice** (now): the junction, its outskirts, the first fights, one quest | the game |
| 2 | **East along the Line to Pleasant Acres** (squares 2 to 8 along y = 0): the dead highway, the cokeworks, the Cul-de-Sacs' near edge, the Line trams, the first far landmarks (the City, the Mountain); the Rust Belt's first pockets below ground | streaming, travel by rail, honest landmarks, a second town, levels |
| 3 | **The Grainlands** and the Spur | a second starting area, Farming, region data and names on entry |
| 4 | **The Shallows near shore and Silt**, the ferry | water travel, deep Fishing, a coastal palette |
| 5 | **Gatehouse and City Central**, the Exchange | the economy, the Line chain's end, the City's planes |
| 6 | **The Greenway** and the Dam; Signal Deep, the first metro station | Woodcutting, Hunting, the Deep Line linking pockets |
| 7 | **The Flats**, the Ore Line | caravans, Drones, the big open map |
| 8 | **The Stack**, **the Sunk Wood** | the second city; the wilderness |
| 9 | **The Cordon** | endgame and PvP |

From milestone 2 on, every milestone also builds its region's pockets below ground.

Each milestone closes its edges honestly: a washed-out bridge, a guarded gate, a fence, deep water. Never an
invisible wall.

## Decisions (user, 2026-12-09)
| Question | Decision |
|---|---|
| World size | **32 x 24 squares**, x -12 to 19, y -10 to 13, **built to be extended**: the outer edges are honest borders (sea, the Teeth, the Cordon fence, the Flats' far dust) that a later expansion can push out. Square coordinates are signed and unbounded, and no data may assume the world's extent. |
| The megacity's position | **Due east, at the Line's end**: City Central at (17,0). |
| PvP | **Inside the Cordon past the decon lines only**; dying to a player there keeps your 3 most valuable items. Gate Zero and the decon camp are safe. Built so that switching PvP off is a one-line change; nothing before the Cordon exists. |
| How much is underground | **Pockets wherever a region needs them**, of any size (a cellar, or the Undercity spanning many squares), each on its own level; most of the world has nothing below it. The Deep Line threads many pockets together. **Levels are uncapped**, up as well as down. Built region by region with the surface. |
| Region names | Working names until each region's milestone starts; the Rust Belt (and the junction's town name) first, then the Grainlands. |
| Tone of the City | **Drama in the streets, satire in the ads**. |
| The Line's ending | **The player's choice, with lasting effects**: the junction takes over the Line, or it is sold to the City. |
| Faction reputation | **A word per faction** (wary, trusted...), shown plainly; it moves prices, dialogue and access. |

## Summary
A 32 x 24 square world, extendable, with the junction near its centre-west; twelve regions (the Rust Belt, the
Grainlands, the Greenway and the Teeth, the Cul-de-Sacs, the Shallows, the Sunk Wood, the Flats, the Fringe and the
City, the Stack, the Cordon, the Deep Line and the Backroads), each feeding another's skills, with pockets below
ground and uncapped levels; four spokes of rising level out of the junction; the Line as both the travel network and the main story, opened
by a handcar and quests rather than currency, and ended by the player; far landmarks drawn where they really are.

**Still open:** names, decided per region as each is built.

**Next three steps (after Milestone 1):** 1) build square streaming and the far-landmark list, and replace the
placeholder skyline; 2) uncapped levels and stairs; 3) plan milestone 2, the Line east to Pleasant Acres.
