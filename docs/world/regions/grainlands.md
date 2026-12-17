# "The Grainlands" (F)

| | |
|---|---|
| Squares | x -12 to -4, y -3 to 3 (63) |
| Levels | 1-25 (the gentle second start) |
| Biome and palette | Hedged fields, old-world wheat, hydroponic greenhouses, poplar windbreaks. Straw gold, greenhouse white, faded tractor red. |
| Architecture | Barns, grain elevators, polytunnels, repaired farmhouses with solar roofs, a cooperative hall |
| Register | Warm with tension: hope that has to be defended |
| Mood | People who decided to plant something, and now have to keep it. |

## Layout (locked 2026-12-16)
`../blueprints/world-west-preview.svg`. From the junction west: the river, a dead solar field (with "Array Halt"), then
patchwork wheat on a straight road grid, farmsteads with trees on their north and west. The Line runs through Grainhold
(grain elevator by the track, passing siding) and on west to "Last Siding" and the Portal in the Western Range. The
square numbers in the table below predate this and are approximate.

## Built
Everything in the locked layout is placed as of 2026-12-16. Models: `tools/blender/west_kit.py` into `client/models/west/`. The map
is generated: edit `tools/world/grainlands.py`, run it, then export the maps; hand edits to `the_west.tscn` are overwritten.
Line stops: Array Halt, Grainhold, Last Siding. The range west of x -576 is scenery and blocks walking.

## Places
| Square | Place | For |
|---|---|---|
| (-10,0) | "Grainhold" | market town, end of the Grain Spur; bank, co-op shop, seed exchange |
| (-6,2) | Greenhouse Seven | quest site; Farming 30+ beds |
| (-8,-2) | the grain elevator | landmark; a sniper who asks visitors to wipe their feet |
| (-5,-1) | the scarecrow parliament | landmark; a side quest about one scarecrow that votes |
| (-11,3) | the Cordon fence | the closed border north; Gate Zero is reached via the Greenway |

## Economy and skills
Trains **Farming** (allotments to greenhouses), Cooking (bakery, smokehouse), Crafting (wool, linen, leather), low
Hunting (pests, rabbits) and Woodcutting (windbreaks, orchards). **Supplies** food and fibre to every town and herbs to
Chemistry; **needs** tools from the Rust Belt, glass and pumps from the City, and protection from the Flats' raiders.

## Factions
The Co-op Federation (votes on everything, twice), seasonal workers from the Backroads, a Stack procurement office
that wants a "long-term food security partnership".

## Quest hooks
1. **Short harvest**: Greenhouse Seven's yield is falling; the cause is a contract, not a pest.
2. **The vote**: the co-op must choose between selling to the Stack and staying free; your favours decide it.
3. **The Spur**: get a train running to Grainhold again, the first piece of the Line players can restore.
