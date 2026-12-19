# World map

**The master map (locked by the user, 2026-12-16)** is `blueprints/world-3-regions.png`, with its land and rail layers in
`world-1-land.png` and `world-2-rail.png`, and the west in detail in `world-west-preview.svg`. It decides the landforms,
the lines, the towns and where each region lies. Where the letter grids below disagree (the west especially), the
pictures win. Stops, places to find and their names are working ones. In short: a Western Range closes the map in the
west and the Teeth in the north; the Line runs straight west to east on low ground; west of the junction come the river,
a dead solar field with a halt in it, then Grainhold and its wheat plain. No mountain between town and farms. A new
character still starts in Brakeman's Cross; the intro may ride in from the range, past Grainhold.

Status: the frame (size, layout, the City's place, what lies below, PvP, the Line's ending, reputation) was settled
with the user on 2026-12-09; see the decisions in `world-plan.md`. All names are **working names** (in quotes the first time) and stay out of code. Regions
have one file each in `regions/`; travel is in `travel.md`, factions in `factions.md`, and how to build it in
`world-plan.md`.

## Scale
- One map square is 64 x 64 tiles. Walking is 1 tile a beat (0.6 s) and running 2, so a square takes **38 s to walk
  across** and about 19 s to run.
- **World: 32 x 24 squares** (2 048 x 1 536 tiles), x from -12 to 19 and y from -10 to 13. The junction's squares
  (0,0) and (1,0) stay where they are. The world can **grow later**: its outer edges are borders a future expansion
  can push out (the sea has a far shore, the Flats run on past the wind farms, the Teeth have a far side, the Cordon's
  fence can move), so nothing may assume the world's extent.
- Crossing it east to west takes about **20 minutes on foot** (10 running, energy allowing); the diagonal about 26. The
  starting region (8 x 7 squares) is about 5 minutes across, and the junction to the megacity's gate about 8 minutes.
- About 50 squares are open sea and 36 are impassable mountain. That leaves about 680 land squares, far more than a small
  team should build at once: `world-plan.md` ships the world region by region, and unbuilt land is closed off by
  coast, mountain, cordon fences or a washed-out bridge.

## Below ground and above
Underground places are **pockets**, not a layer: most of the world has nothing under it. A pocket is as big as it needs
to be, smaller than a square (a cellar) or far bigger than one (the Undercity, the buried rail yard, the Deep Line's
tunnels), and sits on its own **level** below the surface. Levels are not capped: a tower in the City or a deep mine can
stack as many as it needs (decided with the user, 2026-12-09).

Each region has its pockets where its history went down: cellars and culverts in towns, the buried rail yard under the
Rust Belt, storm drains under the Cul-de-Sacs, flooded basements under the Shallows, mine galleries under the Flats and
the Teeth, the Undercity under the City, service levels under the Stack, bunkers under the Cordon. **The Deep Line**
(`regions/deep-line.md`) threads many of them together.

- Ways down and up are visible: stairs, ladders, manholes, shafts, lifts, collapsed ground, station entrances.
- Pockets are built region by region with the surface (`world-plan.md`), never ahead of it.
- A pocket is usually the hard end of its region: levels underground run higher than the surface above.

## Regions
Columns are x, rows are y (north at the top). One letter is one square.

```
   x-12-11-10 -9 -8 -7 -6 -5 -4 -3 -2 -1  0  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16 17 18 19
  13  Q  Q  Q  Q  Q  Q  Q  Q  Q  Q  ^  ^  ^  ^  ^  ^  ^  ^  ^  P  P  P  P  P  P  P  P  P  P  P  P  P
  12  Q  Q  Q  Q  Q  Q  Q  Q  Q  Q  ^  ^  ^  ^  ^  ^  ^  ^  P  P  P  P  P  P  P  P  P  P  P  P  P  P
  11  Q  Q  Q  Q  Q  Q  Q  Q  Q  ^  ^  ^  ^  ^  ^  ^  ^  P  P  P  P  P  P  P  P  P  P  P  P  P  P  P
  10  Q  Q  Q  Q  Q  Q  Q  Q  Q  ^  ^  ^  ^  ^  ^  ^  ^  P  P  P  P  P  P  P  P  P  P  P  P  P  P  P
   9  Q  Q  Q  Q  Q  G  G  G  G  G  G  ^  ^  ^  G  G  G  P  P  P  P  P  P  P  P  P  P  P  P  P  P  P
   8  Q  Q  Q  Q  Q  G  G  G  G  G  G  G  G  G  G  G  G  P  P  P  P  P  P  P  P  P  P  P  P  P  P  P
   7  Q  Q  Q  Q  Q  G  G  G  G  G  G  G  G  G  G  G  G  P  P  P  P  P  P  P  P  P  P  P  P  P  P  P
   6  Q  Q  Q  Q  Q  G  G  G  G  G  G  G  G  G  G  G  G  P  P  P  P  P  P  f  f  f  M  M  M  M  M  M
   5  Q  Q  Q  Q  Q  G  G  G  G  G  G  G  G  G  G  G  G  P  P  P  P  P  P  f  f  f  M  M  M  M  M  M
   4  Q  Q  Q  Q  Q  G  G  G  G  G  G  G  G  G  G  G  G  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
   3  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
   2  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
   1  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
   0  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
  -1  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
  -2  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
  -3  F  F  F  F  F  F  F  F  F  J  J  J  J  J  J  J  J  S  S  S  S  S  S  f  f  f  M  M  M  M  M  M
  -4  W  W  W  W  W  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  f  f  f  M  M  M  M  M  M
  -5  W  W  W  W  W  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  ~  A  A  A  A  A  A  A  ~
  -6  W  W  W  W  W  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  ~  A  A  A  A  A  A  A  ~
  -7  W  W  W  W  W  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  C  ~  A  A  A  A  A  A  A  ~
  -8  W  W  W  W  W  C  ~  ~  C  C  C  C  C  C  C  ~  ~  C  C  C  C  ~  ~  ~  A  A  A  A  A  A  A  ~
  -9  W  W  W  W  W  ~  ~  ~  C  ~  ~  ~  ~  ~  C  ~  ~  ~  C  ~  ~  ~  ~  ~  A  A  A  A  A  A  A  ~
 -10  W  W  W  W  W  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  ~  A  A  A  A  A  A  A  ~
```

| Key | Region (working name) | File | Squares | Levels | Register |
|---|---|---|---|---|---|
| J | "The Rust Belt" (the junction's country) | `regions/rust-belt.md` | 56 | 1-20 | grim, human, dry |
| F | "The Grainlands" (co-op farms) | `regions/grainlands.md` | 63 | 1-25 | warm, with tension |
| G | "The Greenway" (forest over the highways), with "the Teeth" (^) | `regions/greenway.md` | 69 + 36 | 15-40 | quiet, eerie |
| S | "The Cul-de-Sacs" (dead suburbs) | `regions/cul-de-sacs.md` | 48 | 20-40 | dry humour, satire |
| C | "The Shallows" (drowned coast) | `regions/shallows.md` | 87 | 20-45 | salt, nerve, humour |
| W | "The Sunk Wood" (wilderness, no towns) | `regions/sunk-wood.md` | 35 | 45-70 | silence, awe |
| P | "The Flats" (dust plains) | `regions/flats.md` | 114 | 35-60 | hard, open, laconic |
| f, M | "The Fringe" and the megacity, "the City" | `regions/city.md` | 33 + 66 | 30-99 | drama, satire, neon |
| A | The arcology, "the Stack" | `regions/stack.md` | 42 | 40-70 | satire of procedure |
| Q | "The Cordon" (quarantine) | `regions/cordon.md` | 68 | 60-99 | dread |
| - | "The Deep Line" (old metro, underground) | `regions/deep-line.md` | under all | 25-85 | secrets |
| - | "The Backroads" (off-rail rural life) | `regions/backroads.md` | along the roads | 5-60 | warm, lonely, funny |

Each region's visual weighting (tech density, palette, landmark) is one table in `art-direction.md` > Regions. The
Rust Belt is the salvage frontier; the City is where the dense neon pays off.

## Travel lines and places
`=` rail, `+` the ring road, `r` the river and canal, `:` the coastal ferry, `^` mountains. Letters are places.

```
   x-12-11-10 -9 -8 -7 -6 -5 -4 -3 -2 -1  0  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16 17 18 19
  13  .  .  .  .  .  .  .  .  .  .  ^  ^  ^  ^  ^  ^  ^  ^  ^  .  .  .  .  .  .  .  .  .  .  .  .  .
  12  .  .  .  .  .  .  .  .  .  r  ^  ^  ^  ^  ^  ^  ^  ^  .  .  .  .  .  .  .  .  .  .  .  .  .  .
  11  .  .  .  .  .  .  .  .  .  r  ^  ^  ^  i  ^  ^  ^  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .
  10  .  .  .  .  .  .  .  .  .  r  ^  ^  ^  ^  ^  ^  ^  =  =  =  =  g  .  .  .  .  .  .  .  .  .  .
   9  .  .  .  .  .  .  .  .  .  r  .  ^  ^  ^  .  .  .  f  .  .  .  .  .  .  .  .  .  .  .  .  .  .
   8  .  .  .  .  .  .  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  .  .  .  .  .  .  .  .  .  .
   7  .  .  .  .  .  .  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  .  .  .  .  .  .  .  .  .  .
   6  .  .  .  .  m  .  .  .  .  r  .  h  .  .  .  .  .  =  .  .  .  .  .  .  .  .  .  .  .  .  .  .
   5  .  .  .  .  .  +  +  +  +  +  +  +  +  +  +  +  +  =  +  +  +  +  +  .  .  .  .  .  .  .  .  .
   4  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  +  .  .  .  .  .  .  .  .  .
   3  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  +  .  .  .  .  .  .  .  .  .
   2  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  +  .  .  .  .  .  .  .  .  .
   1  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  =  .  .  .  .  +  .  .  .  .  .  .  .  .  .
   0  .  .  b  =  =  =  =  =  =  =  =  =  a  =  =  =  =  =  =  c  =  =  =  =  d  =  =  =  =  e  =  =
  -1  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  .  .  .  .  .  +  .  .  .  .  =  .  .  .  .
  -2  .  .  .  .  .  +  .  .  .  r  .  .  .  .  .  .  .  .  .  .  n  .  +  .  .  .  .  =  .  .  .  .
  -3  .  .  .  .  .  +  +  +  +  +  +  +  +  +  +  +  +  +  +  +  +  +  +  .  .  .  .  =  .  .  .  .
  -4  .  .  .  .  .  .  .  .  .  r  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  =  .  .  .  .
  -5  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  ~  .  .  .  =  .  .  .  ~
  -6  .  .  .  .  k  .  .  .  .  .  .  .  .  .  j  .  .  .  .  .  .  .  .  ~  .  .  .  l  .  .  .  ~
  -7  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  .  ~  .  .  .  .  .  .  .  ~
  -8  .  .  o  .  .  .  ~  ~  .  .  .  .  .  .  .  ~  ~  .  .  .  .  ~  ~  ~  .  .  .  .  .  .  .  ~
  -9  .  .  .  .  .  ~  ~  ~  .  ~  ~  ~  ~  ~  .  ~  ~  ~  .  ~  ~  ~  ~  ~  .  .  .  .  .  .  .  ~
 -10  .  .  .  .  .  ~  :  ~  :  ~  :  ~  :  ~  :  ~  :  ~  :  ~  :  ~  :  ~  .  .  .  .  .  .  .  ~
```

| | Place | Square | What it is |
|---|---|---|---|
| a | the junction | (0,0)-(1,0) | starting town; the Line's dead middle |
| b | "Grainhold" | (-10,0) | co-op market town; end of the Grain Spur |
| c | "Pleasant Acres" | (7,0) | a gated estate that still holds residents' meetings |
| d | "Gatehouse" | (12,0) | the City's outer checkpoint town, the Fringe's market |
| e | City Central | (17,0) | the Line's terminus; the Exchange hall beside it |
| f | "Halt Nine" | (5,9) | Ore Line depot where the Greenway meets the Flats |
| g | "Windward" | (9,10) | wind-farm town; caravan yard |
| h | "Overpass" | (-1,6) | a village built on and under a broken highway bridge |
| i | the Dam | (1,11) | the only pass through the Teeth; a hydro dam still humming |
| j | "Silt" | (2,-6) | the biggest stilt village; ferry hub |
| k | "Last Light" | (-8,-6) | a lighthouse keeper's camp at the edge of the Sunk Wood |
| l | the Stack's Visitor Gate | (15,-6) | the arcology's only public entrance |
| m | "Gate Zero" | (-8,6) | the Cordon's checkpoint, half-abandoned |
| n | "the Mountain" | (8,-2) | a landfill grown into a hill, with its own weather |
| o | the seed vault | (-10,-8) | sealed, half-sunk, wanted by four factions |

The river rises above the Dam, runs south through the Greenway, becomes the junction's canal at (-3,0) (a cut runs east
along the Line through the town) and reaches the sea at (-3,-5). The ring road is the pre-collapse orbital highway; the
Backroads live along it.

## Progression geography
The junction is the hub. Four spokes lead out, each rising in level, so a player always has two or three places at
their level in different directions:

| Levels | Where | Spoke |
|---|---|---|
| 1-20 | the Rust Belt; the Grainlands' near farms | start |
| 15-30 | the Greenway's south edge, Pleasant Acres, the Shallows' near shore | north, east, south |
| 25-45 | the deep Greenway, the Cul-de-Sacs, Silt, the Fringe, the Deep Line's first stations | all four |
| 35-60 | the Flats, the City's mid-levels, the Stack's public floors, the outer Shallows | north-east, east, south-east |
| 45-70 | the Sunk Wood, the Stack's restricted floors, the Undercity, deep metro | south-west, east |
| 60-99 | the Cordon, the Spires, the deepest Deep Line | north-west, east, down |

The pull outward: quest chains end with a reason to go further (the next station on the Line, a letter for someone in
Silt), resources run out of quality near home, and each region sells what the next one needs. Reasons to come back:
the Line's repair is a world project told in the junction (its stations are where each region's chain begins);
high-level Salvaging, Fishing and Excavation sites sit inside low-level regions behind level checks (the deep heap
under the junction's yard, the canal's cold pool, the Rust Belt's buried rail yard); and the Backroads' homesteads and
truck stops keep repeatable work for every level.

## Points of interest (40)
| Place | Region | Type | One line |
|---|---|---|---|
| The buried rail yard | Rust Belt | dungeon | A marshalling yard under a collapsed embankment; locomotives in the dark |
| The cokeworks | Rust Belt | skill site | Hot slag that never quite cooled: high-level Salvaging |
| The canal's cold pool | Rust Belt | skill site | A deep lock where the big mudcarp hide |
| The signal box's cellar | Rust Belt | quest site | The relay room behind the watcher's light |
| The scarecrow parliament | Grainlands | landmark | A field of scarecrows dressed as a pre-collapse cabinet |
| Greenhouse Seven | Grainlands | quest site | The co-ops' best greenhouse, its harvest mysteriously short |
| The grain elevator | Grainlands | landmark | Tallest thing west of the City; a sniper lives in it, politely |
| The sheep that count | Grainlands | secret | A flock with ear-tag transponders still reporting to a dead server |
| Overpass | Greenway | rest stop | A village on a broken bridge; rope lifts, a bank in a toll booth |
| The drowned interchange | Greenway | dungeon | A cloverleaf flooded to the deck, eels in the tunnels |
| The radio mast | Greenway | landmark | Blinks at night; a hermit runs a call-in show for no one |
| The Choir's clearing | Greenway | quest site | A cult that sings to the mast at dusk |
| The Dam | Teeth | landmark | The only pass north-west; the turbines still turn for someone |
| The HOA archive | Cul-de-Sacs | quest site | Forty years of violation notices; one is a confession |
| The model home | Cul-de-Sacs | secret | Perfectly kept, every day, by something |
| The Mountain | Cul-de-Sacs | skill site | A landfill hill: Salvaging and Excavation at every level |
| The drive-in | Cul-de-Sacs | rest stop | A cinema lot turned night market; films on bedsheets |
| Silt | Shallows | rest stop | Stilt village, ferry hub, the coast's bank and fishmonger |
| The flooded mall | Shallows | dungeon | Three floors underwater, the food court on top |
| The prison barge | Shallows | quest site | Anchored offshore; still holds prisoners, nobody knows whose |
| The tide clock | Shallows | landmark | A seawall clock that tells the tide, not the hour |
| The lighthouse | Sunk Wood | landmark | The keeper at Last Light keeps it lit for ships that stopped coming |
| The seed vault | Sunk Wood | quest site | Sealed stores of the old world's crops; four factions want the door |
| The crashed airship | Sunk Wood | dungeon | A cargo dirigible in the canopy, its hold still sealed |
| The whale fall | Sunk Wood | secret | A whale skeleton in a flooded forest, far from any sea |
| Windward | Flats | rest stop | Wind-farm town; the caravans' yard and auction |
| The glass field | Flats | skill site | Sand fused in a blast; Excavation of the old airbase |
| The solar sea | Flats | landmark | Panels to the horizon, half of them stolen; mirrors at noon |
| The tollhouse republic | Backroads | quest site | A family that declared their toll booth a nation |
| The circuit shrines | Backroads | landmark | Roadside shrines of old circuit boards; leave a part, take a part |
| The all-night diner | Backroads | rest stop | Never closed; the cook has an opinion on every region |
| Gatehouse | Fringe | rest stop | The City's checkpoint town: forms, queues, the best noodles |
| The Exchange | City | landmark | The market hall at City Central; the economy's heart |
| The Undercity pumps | City | dungeon | The machines keeping the City's feet dry, and what lives there |
| The ad cathedral | City | landmark | A tower of screens selling faith in brands |
| The Stack's visitor centre | Stack | quest site | A free tour; nobody has finished it |
| The Ministry of Forms | Stack | quest site | Issues the permit needed to apply for permits |
| Gate Zero | Cordon | rest stop | The last bank; soldiers who stayed after the orders stopped |
| The bloom | Cordon | dungeon | The heart of the quarantine: something growing in the old research campus |
| The archivists' station | Deep Line | secret | Monks who keep the old net on paper, deep in the metro |
