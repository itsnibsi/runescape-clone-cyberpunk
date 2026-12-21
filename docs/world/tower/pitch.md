# The Dead Tower (paper design)

Names are placeholders. **Footing** (the town sits at the foot). **Concord** (a cheerful brand for a building that
failed its residents). Pictures: `plan.png` (ground, in tiles), `skyline.png` (the whole arc, beyond the slice).

## Hook
One huge, symmetrical, dead arcology fills the horizon. You live in the camp at its foot, go in, strip it and haul
things home, and the town comes back because of what you carried: lamps, people, then the tower's own windows.
**The town is your progress bar, and you can walk around in it.**

## Core loop
- **30 seconds:** strip a shutter beside a rat. Quietly (pry) or for more (rip, which draws rats).
- **10 minutes:** read one line off the board, go and get it, make it if it must be made, hand it in, **see that
  line's own light come on**.
- **3 hours (full game, not the slice):** several projects, in your chosen order, each opening a place and a person.

## First 30 minutes
Minutes are computed play (table below) times 1.5 for reading and wrong turns. Untested.

| Min | What happens |
|---|---|
| 0-2 | Dusk, one barrel fire, the black tower. Reeve hands you a pry bar; Sutter a hand line and two ration bars. |
| 2-4 | Strip a causeway wreck (steel). Thin, safe loot. |
| 4 | **First ask: the gate lamp**, 8 scrap steel and 6 cable coil. |
| 4-9 | East arcade: wire from shutters, rats that see you. Pry or rip. |
| 9-11 | Coil the wire at the bench, hand in. **The gate lamp comes on.** The work opens the cell room (Salvaging 5). |
| 11-19 | Three lines, any order: two cell packs light the street; five cooked fish open Sutter's kitchen; one charge cell lights the first band of tower windows. |
| 19 | **Lights done.** Board offers **Water** or **Clinic**; you pick. |
| 19-30 | First project: a new room inside (pump hall or pharmacy). |
| 30-42 | The other project. When both are done Ibby arrives with a cart and asks what else is up there. **Slice ends.** |

## Skills: every one feeds the town
The nine in `content/data/core/stats.toml`; no new skill. Ranged waits for drones, after the slice.

| Skill | Takes from | Gives to |
|---|---|---|
| Salvaging | pry bar from Reeve | steel, wire, cells; levels open richer sources |
| Fabrication | salvage | cable coil, cell pack, charge cell, pipe |
| Fishing | hand line from Sutter; the moat | raw fish |
| Cooking | fish | **meals the board asks for**, and health in chained fights |
| Attack, Strength | pry bar as a weapon | motors off sweepers, rags off rats |
| Defence | armour (later) | survives the pump hall longer |
| Constitution | trained by dealing damage | longer runs, bigger hauls |
| Ranged (deferred) | nails | drones, after the slice |

## Where things come from
Town goods are **bulky and do not stack** (cable coil, cell pack, pipe, motor, med case), asked in small counts.
"New" means not in `content/data` today.

| Thing | Source and gate | Change to content |
|---|---|---|
| Pry bar, hand line | given in town; given again if you own none | script; I found no starting kit |
| Scrap steel | causeway and gate-hall wrecks (thin); atrium cart, pump hall (dense); Salvaging 1 | exists |
| Copper wire | arcade shutters, Salvaging 1 | new source (the cable spool needs 5) |
| Cable coil | bench, Fabrication 1: 3 wire | new item and recipe |
| Spent cell | cell racks, Salvaging 5 | new source (today only one boss-like NPC drops it) |
| Cell pack | bench, Fabrication 1: 3 spent cells | new item and recipe |
| Charge cell | bench, Fabrication 3: 1 spent cell, 2 wire | exists |
| Fish, cooked | one moat spot, Fishing 1; barrel fire, Cooking 1 (burns at first) | exists |
| Pipe length | bench, Fabrication 3: 2 steel | recipe is level 12; lower it (cokeworks uses it too) |
| Servo motor | sweeper: **your first kill always drops one**, then 1 in 3 | script on `deal:player`; today needs Salvaging 50 |
| Rag | rats | exists; raise the drop to 1 in 2 |
| Med case | pharmacy cabinets, Salvaging 5 | new item and source |

## The town rebuilds
One fixed stage, **Lights**, then projects in the order you choose. Each line has its own flag: finishing it lights
or builds its own thing at once. Hand in any amount; nothing decays, nothing is raided.

| Project | Lines (what each one changes) | Verbs | New place | New people |
|---|---|---|---|---|
| **Lights** | 8 steel + 6 coil (gate lamp); 2 cell packs (street); 5 cooked fish (Sutter's kitchen); 1 charge cell (tower band) | salvage, fabricate, fish, cook | cell room | Sutter's stall |
| **Water** | 6 pipe (tank stands); 2 servo motors (pumps thump, washing lines) | fight, fabricate | pump hall, opened by power | two residents at the tap |
| **Clinic** | 4 rags (beds); 4 med cases (the one good machine); 6 cooked fish (patients stay) | fight, salvage, cook | pharmacy behind the arcade | two patients |

Later, after the slice: **Market** (stalls roofed, a store), **Lift** (a car climbs the tower's face), **Beacon**
(the crown lights).

## Time budget
Computed from the game's formulas with expected values: 2.4 s a work turn, 1.8 s cooking, 65% gather chance at
level 1, rats 25 health, pry bar damage, 0.45 s a tile. Sweeper assumed: 45 health, attack 5, strength 8, defence 3,
a swing every 8 beats. Excludes reading, deaths, regeneration and dodging.

| Part | Active minutes | Fights | Damage taken | Levels after |
|---|---|---|---|---|
| Gate lamp | 4.3 | 3 rats | 89 | Salvaging 5, Fabrication 2 |
| Rest of Lights | 5.4 | 2 rats | about 60 | Salvaging 6, Fabrication 3 |
| **Lights** | **9.7** | 5 rats | | |
| Water | 7.4 | 4 sweepers | 236 | Fabrication 6 |
| Clinic | 7.7 | 8 rats | 213 | Cooking 3, Fishing 4 |
| **Slice** | **24.8** (37 to 50 real) | | | |

So the slice is under an hour. Health is 100 and a fish heals 30: food matters in the two projects, and a
careless newcomer can already be knocked out during the first ask. That is intended; tune in play.

## Floor 1: the Concourse
Ground level inside the walls, 56 x 44 tiles. The shell is mirrored; the slice opens the east arcade and both back
rooms, and the west arcade is sealed. **Only the town is safe.** The gate hall has no healing zone.

| Room | Holds (dense loot sits beside danger) | Danger | Story detail |
|---|---|---|---|
| Gate hall | one wreck | none placed | a recorded welcome to nobody |
| Atrium | a crashed delivery cart (steel) | one sweeper on a loop | a mural with every window lit |
| East arcade | 6 wire shutters; pharmacy behind | rats | "Closing early today" on every door |
| Cell room (NE) | cell racks | rats | amber lamps still cycling |
| Pump hall (NW) | steel | two sweepers | a maintenance log, the last pages in one hand |

- **Sources run out:** 3 to 6 items, then dead for 60 s, so a run is a route.
- **One shutter type, two ways.** *Pry:* slow, quiet. *Rip:* more wire, and the noise brings rats.
- **Rats get eyes** (`sight`, none today). Their combat level goes from 2 to 6, or they stop attacking a player above
  level 4. Dogs already have sight and are not in the slice.
- **The sweeper winds up** before a heavy blow. Stepping away should answer it.

**Later floors (deferred):** 2 Homes, tenants' systems still obeying. 3 Grow decks gone to jungle. 4 Works that
still run at night. 5 Care, which wants to treat you. 6 Records, why Concord emptied. 7 Crown and beacon.

## Danger, death, reward
- **Reward rises with danger:** thin loot at the gate, dense loot among rats and sweepers.
- **Death works as today:** you wake at a clinic point, your bag waits where you fell for 15 minutes, the clinic
  bills the bank. Worn gear stays. Handed-in goods are never lost.
- Floors are hand-made and fixed. Town is safe; nothing follows you home.

## Characters
| Name (why this placeholder) | Who | Tone | When |
|---|---|---|---|
| Reeve (an old village steward) | the board and ledger | dry, tired, exact | slice |
| Sutter (sutlers fed armies) | cook, first stall | warm, gossips | slice |
| Ibby (a kid's nickname) | tinker who wants to open the machines | fast, funny | the slice's last scene |
| Quill (keeps records) | medic | carries the drama | later |
| Latch (what a climber opens) | has been higher than anyone | guarded | later, with the lift |

## Why it is fun, and where it could be boring
**Fun:** every line changes something you can see; "one more shutter" against the noise; one place you learn well.

**Honest risks:** the board is still a shopping list; salvaging is click-and-wait; two enemy kinds wear thin fast;
the walk from arcade to bench may drag; rip may simply always be right (or never); under an hour is a taste, not a game.

## Smallest playable slice
Town, causeway, gate hall, east arcade, atrium, cell room, pump hall, one moat spot; rat and sweeper; Reeve and
Sutter; Lights, then Water and Clinic. **Test: does the player want to see what the next line changes?**

**Engine work, in order** (new, shared by server and client; tests first where saves or protocol change):
1. **Sources run out** and refill, with an empty look. Nothing does this today.
2. **Things that appear** once a flag is set, with collision: the reverse of today's `cleared_by`.
3. **People who move in:** the same flag on placed NPCs.
4. **A second way to work a thing.** A work run starts only from the skill's one option, so Pry/Rip needs this.
5. **Noise:** a script verb that sends nearby creatures at you. None exists.
6. **A skyline** backdrop seen from town, with window bands on flags. The most important picture in the game.
7. **A wind-up you can see**, and a blow that misses if you left.

**Content only:** map and safe zone, new items, sources and recipes, rats, sweeper, hand-ins (`exchange`, `set_var`),
the board as dialogue and quest journal, the first-kill motor. Death, cache, bank and combat exist.

**Unchecked:** whether lamp models swapped by flags are light enough at 60 fps; where the clinic wake point is
configured; whether a delayed blow already misses a target that walked off.
