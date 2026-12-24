# Skills

Code: the rules are scripts (`content/scripts/server/skills/{gather,make}.luau`, chances in `server/shared/chances.luau`)
and `data` fields (`data/core/stats.toml`, recipes, things gathered from); the engine keeps XP and levels
(`server/src/world/skills.rs`, `shared::xp`) and the Make window (`server/src/world/station.rs`); client
`ui/skills_panel.gd`, `ui/xp_drops.gd`, `ui/make_panel.gd`.

Eleven skills so far (`data/core/stats.toml`): Salvaging, Fabrication, Fishing, Cooking, Excavation and Bounty Hunting, and Attack,
Strength, Defence, Constitution and Ranged (`combat.md`), levels 1 to 99 on the classic curve. Constitution starts at 10.

## Who supplies whom
| Skill | Needs | Gives | Supplies |
|---|---|---|---|
| Salvaging | pry bar, then cutting torch, hydraulic spreader, thermal lance | scrap, wire, spring steel, then one part per tier (solar cell to sealed core) | Fabrication |
| Fishing | hand line, eel trap, fish net, cage pot, longline rig, drift trawl | raw fish, twelve kinds | Cooking |
| Fabrication | the metals and parts; fish oil | the tools above, parts, armour, a blade, power packs, fish tins | Salvaging and Fishing (tools), Cooking (tins), combat and implants |
| Excavation | site brush, then site pick; scrap steel, wire, spring steel | restored finds, to sell | takes from Salvaging and Fabrication |
| Bounty Hunting | combat | scrip; markers for gauntlets, jerky, a mask | takes the combat skills and food |
| Cooking | raw fish; fish tins | cooked and tinned fish, fish oil | healing in a fight; Fabrication (oil) |

The ladders (every rung to 99, the interlocks and the measurements) are `progression-ladders.md`; the tables below are the
first rungs only.

## Gathering
- Click a source: walk up to it, then a turn every 4 beats (2.4 s), each with a chance of one item and its XP, until the
  inventory is full or something else is asked for. Sources do not run out.
- The level, the tool (carried or worn) and room are checked at the start and at every turn.
- Asking for what is already being done changes nothing.
- The chance rises from the first figure at the required level to the second 20 levels above it.

| Source | Level | XP | Chance % | Tool |
|---|---|---|---|---|
| Slag heap | 1 | 15 | 65-92 | pry bar |
| Cable spool | 5 | 20 | 70-94 | pry bar |
| Derailed wagon (north of the line, east of the platform) | 15 | 46 | 70-92 | pry bar |
| Fishing spot | 1 | 15 | 65-92 | hand line |
| Eel run | 5 | 22 | 60-90 | eel trap |
| Deep water (west along the canal) | 15 | 36 | 75-95 | hand line |

The pry bar and hand line lie where they are used and Bel sells both. The eel trap cannot be bought, only made.

## Digging
Excavation (`Dig`) does not use the gathering loop. Its own script is `skills/dig.luau`, its numbers `shared/digs.luau` and
`objects/digs.toml`. Every turn is 4 beats, always gives XP, and does three things:
- **Uncovers the find** by the tool's precision (site brush 10, site pick 15, made at Fabrication 10). At the spot's depth one of its
  two broken finds comes out. Progress is kept per kind of spot, for each player, through logging out and a full pack.
- **May give the site's material** (the chance rises with level as in gathering) **and spoil** (half the turns).
- **Follows the survey drone.** It hovers over one spot of the kind, seen only by its owner. Digging under it adds 10 to its signal, digging
  elsewhere takes 10. From 40: a tenth more uncovered, a fifth more XP. At 100: that turn uncovers double and surely gives a material, and the
  signal falls to 60. One turn in seven under it, it moves to another spot.

Hotspots never run out. **Caches** give only the material, quickly, by the gathering loop, and do run out.

| Hotspot | Level | XP a turn | Depth | Material | Finds |
|---|---|---|---|---|---|
| Collapsed kiosk (north of the rails, by the Tower Gate) | 1 | 5 | 60 | plastic offcut | cracked handset, jammed ticket printer |
| Buried office (south of Market Road, west of the Cross) | 5 | 8 | 90 | circuit shard | dead badge reader, tarnished name plate |
| Sunken server room (by the canal, east of the Cross) | 15 | 14 | 140 | glass lens | scorched memory core, seized cooling fan |

Caches: crushed counter (1, plastic) and flattened screens (5, circuits). **Spoil sieve** (by the kiosks): ten spoil make one material, of a site
your level allows.

**Restoring** at the sorting table (`Restore`) is ordinary making, and the larger part of the XP.

| Restores | Takes, besides the broken one | Level | XP |
|---|---|---|---|
| Working handset | 2 plastic, 1 scrap steel | 1 | 50 |
| Working ticket printer | 3 plastic | 1 | 50 |
| Working badge reader | 2 circuits, 1 copper wire | 5 | 100 |
| Polished name plate | 2 plastic, 1 circuit | 7 | 105 |
| Restored memory core | 2 lenses, 2 circuits, 1 spring steel | 15 | 260 |
| Running cooling fan | 3 lenses, 3 copper wire | 17 | 275 |

### Collectors
Wen (by the first kiosks) and Idris (by the server rooms) want sets of restored finds (`npcs/collectors.luau`, sets in `shared/collections.luau`).
A piece is taken once per set and pays **finder's chits**; the last one also pays a bonus and Excavation XP, and the set starts again. Pieces
can be handed in one by one. Chits cannot be sold or traded.

| Set | Who | Pieces (chits each) | Bonus | XP |
|---|---|---|---|---|
| Closing Time | Wen | handset 1, ticket printer 1 | 3 | 60 |
| Head Office | Wen | badge reader 2, name plate 2 | 6 | 150 |
| Still Running | Idris | memory core 5, cooling fan 5 | 15 | 500 |
| One of Everything | Idris | all six, as above | 25 | 700 |

| Wen sells | Chits | Does |
|---|---|---|
| Steady the drone | 15 | it moves one turn in 12, not 7 (for good) |
| Better receiver | 30 | the signal climbs 15 a turn, not 10 (for good) |
| Survey pick | 60 | precision 20 |

To move a hotspot, change its place in the map, its drone's, and `places` in `objects/digs.toml`; a server test compares them.
`studio sim progression excavation` treats a find as already in hand, so its minutes are too few.

## Contracts
Bounty Hunting has no tool and no turns. **Halka**, the fixer in Brakeman's Cross (`npcs/fixer.luau`), gives one contract at
a time, picked by the world's RNG from those the level allows; the table is `shared/contracts.luau`. `skills/bounty.luau`
counts the kills on `fell:<npc>`, so a kill counts only for whoever gets the drop, and not when guards did most of the work.
Each counted kill gives Bounty Hunting XP on top of the combat XP and says how far along the contract is. Halka also says
how it stands, and pays a finished one: scrip and **markers** together, or nothing if the pack has no room (it keeps).
Dropping costs one marker, from the pack or else the bank, and is free with none. State is `var.bounty_contract` (row of the
table, 0 none) and `var.bounty_done`; rows are not reordered.

| Level | Contract | XP a kill | XP all | Scrip | Markers |
|---|---|---|---|---|---|
| 1 | 8 slag rats | 20 | 160 | 30 | 2 |
| 1 | 8 feral dogs | 22 | 176 | 30 | 2 |
| 5 | 15 feral dogs | 30 | 450 | 80 | 4 |
| 10 | 6 scavengers | 70 | 420 | 70 | 4 |
| 15 | the yard shunter | 500 | 500 | 80 | 6 |

| Markers buy | Price | Is |
|---|---|---|
| Handler's gauntlets | 12 | armour 3, hands (Fabrication makes nothing there) |
| Jerky, five strips | 2 | stackable food, heals 20 as a ration bar does |
| Hunter's mask | 20 | looks only |

Markers and what they buy cannot be sold or traded (value 0).

## Making
- Click the workbench (`Fabricate`) or the cookfire (`Cook`), or use an ingredient on it, for the make window: a line per
  recipe with what it takes, dimmed until the level and ingredients are there. What can be made now is on top. It lists what
  you have the level for and the next two things; the rest is behind "Show N more", and six lines show at once.
- Using an ingredient skips the window and makes one when there is nothing to choose: you carry exactly one of it, one
  recipe at that station takes it, and it can be made now. So a lone raw fish just cooks; scrap steel, which several
  recipes take, still asks.
- A click on a line makes 1, 5, 10 or All, one per turn: 4 beats at the bench, 3 over the fire. Right click offers every
  amount and a typed one.
- A turn takes the ingredients and gives the result together or not at all, and saves at once (`craft` audit lines).
- It stops when the amount is done or something is missing, or when something else is asked for. Clicking the station
  again stops it and reopens the window.
- Cooking can burn: 40% at the recipe's level, falling evenly to nothing at the level in the table. A burnt fish gives no
  XP.

| Recipe | Takes | Level | XP | Burns until |
|---|---|---|---|---|
| Shiv | 1 scrap steel | 1 | 15 | |
| Eel trap | 1 scrap steel, 2 copper wire | 5 | 75 | |
| Welding mask | 1 spring steel, 1 copper wire | 15 | 100 | |
| Canal fish | 1 raw canal fish | 1 | 15 | 11 |
| Eel | 1 raw eel | 5 | 22 | 15 |
| Mudcarp | 1 raw mudcarp | 15 | 50 | 25 |

Recipes are `[recipe.<name>.data]` tables in `content/data/recipes/`: the script reads them with `def`, and
`content-check` checks their items, station and levels.

## Adding a source
Give an object, or an NPC that stands in the water (`in_water`), the skill's option (`Salvage` or `Fish`) and a
`data.gather` table:

```toml
data.gather = { stat = "stat.salvaging", level = 5, xp = 20, item = "item.copper_wire", tool = "item.pry_bar", chance = [45, 85] }
```

**Several ways to work it.** `ways` names menu options and what each does differently; the thing's `options` lists them, the left
click's first. Each may set `count` (how many a success brings; XP is for each), `chance`, `turn_beats` and
`noise` (tiles off that a success is heard, `combat.md`); what it leaves out is as
the thing says. The wire shutter is the first: *Pry*, and *Rip* for two at a time, which draws rats.

```toml
options = ["Pry", "Rip"]
data.gather = { ..., ways = { Pry = {}, Rip = { count = 2, noise = 8 } } }
```

Place it on a map (`docs/design/maps.md`). Fishing spots are NPCs, not objects, so that they can move.

## Moving spots
Every 1 to 3 minutes (`content/scripts/server/skills/fishing_spots.luau`) each spot moves to another of its places,
watched or not. Each has two more places besides home, set as route stops on the map, and never goes where
another NPC stands. Whoever was fishing it stops with "The fish have moved on."; whoever was still on the way follows it
if it is in view. Others see it vanish and, a tick later, appear.

## Seeing it
The Skills window gives each skill a card: level/maximum, the XP to the next level and a thin bar through the current one
(red at its start, green near the next). The total has its own card; hovering a skill gives its XP. XP gains rise
beside the minimap. Once a skill has gained XP this session, its ladder also says how much, at what pace and how long to the next level. Clicking a skill opens its ladder in the same window: every level that unlocks something, what is
yours, the next one, and the rest dimmed with how many levels away they are. Clicking a rung you have not reached pins it as
a goal (`client/scripts/ui/goals.gd`): it shows on the tracker with a bar, and reaching it says so in Messages and unpins it. A level-up is a line in Messages naming what it opened, and a working character plays `Interact`.

## Dev command
`::setlevel <skill> <level>`, e.g. `::setlevel fishing 15`. `::xp <skill> <amount>` grants XP the real way (gain event, level-up message), for trying the XP ring.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Skill list
Levels 1–99 using the **classic RuneScape XP curve formula** (the math is fine to reuse). Total level and
combat level are shown. Virtual levels above 99 are out of scope for now.

| Category | Skill | RS analogue | Feeds into |
|---|---|---|---|
| Combat | Attack, Strength, Defence | same | melee |
| Combat | Ranged | Ranged | firearms, bows, thrown |
| Combat | **Netrunning** | Magic | quickhacks: damage, debuffs, utility, teleports via net relays |
| Combat | Constitution | Constitution | life points, implant capacity |
| Combat | **Firmware** | Prayer | protection and boost programs run off implant charge; trained by installing scavenged firmware |
| Combat | **Drones** | Summoning | combat and utility drone companions |
| Gathering | **Salvaging** | Mining | scrap metal, ore, components from wrecks and slag heaps |
| Gathering | Woodcutting | same | the forests still exist; wood is valuable |
| Gathering | Fishing | same | toxic canals to clean coastal waters (risk vs. reward) |
| Gathering | Hunting | Hunter | mutated and feral fauna, traps |
| Gathering | Farming | same | allotments, hydroponics bays, rooftop gardens |
| Gathering | **Excavation** | Archaeology | dig pre-collapse ruins for artifacts, lore and old tech |
| Artisan | **Fabrication** | Smithing | metal parts, melee weapons, armor plating |
| Artisan | **Gunsmithing** | Fletching | ranged weapons, ammunition |
| Artisan | Crafting | same | textiles, leather, light armor, jewelry-equivalents (signal rings, amulet-like chips) |
| Artisan | Cooking | same | food (healing) |
| Artisan | **Chemistry** | Herblore | stims, antitoxins, combat boosts |
| Artisan | **Coding** | Runecrafting | writes quickhack chips that Netrunning consumes |
| Artisan | **Cybernetics** | (new) | builds and installs implants |
| Artisan | Construction | same | player hideout (later milestone) |
| Support | **Parkour** | Agility | courses across rooftops and ruins, shortcuts |
| Support | **Infiltration** | Thieving | pickpocketing, lockboxes, terminals, stalls |
| Support | **Bounty Hunting** | Slayer | contracts from fixers |

Keep the dependency web explicit: for each skill, "Who supplies whom" lists its inputs, outputs and which other skills
it supplies.
