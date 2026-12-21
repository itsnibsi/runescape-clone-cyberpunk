# Progression ladders (Salvaging, Fishing, Cooking, Fabrication)

Status: **implemented in `content/`, unplaced above the first few rungs, not yet played.** Every name and line below is a
placeholder (`docs/decision-log.md`, 2026-12-21). The problem it fixes and the measurements are in `grind.md`.
Re-measure with `studio sim progression <skill> --from 1 --to 99` (Cooking and Fabrication also print `materials`).

## Rules this ladder follows
1. **A rung changes what you do**, not a number: a new place, a new tool you must make, a new item that opens recipes.
2. **No gap over 10 levels** in any skill without a new source, recipe or tool.
3. **Each tier is the best XP choice from the level it opens** (sources are `[80, 95]` percent, so a new tier beats the old
   one at once; `studio sim` shows it). Methods that stay worse exist for a stated reason (below).
4. **Skills feed each other at no worse than about 1:3 of time.** A crafter's recipes take about two gathered units per turn, and
   the feeding skill's chance at the level it opens is 70% or more.
5. **A tool for the next tier is made by the other skill from this tier's parts**, so no skill can skip its neighbours.

## The web
| From | To | By |
|---|---|---|
| Salvaging | Fabrication | every metal and part: scrap steel, wire, spring steel, then one part per tier (solar cell ... turbine blade) |
| Fabrication | Salvaging | the **tool** each tier needs: pry bar (bought) → cutting torch (30) → hydraulic spreader (50) → thermal lance (70) |
| Fabrication | Fishing | the **tool**: hand line (bought) → eel trap (5) → fish net (20) → cage pot (30) → longline rig (50) → drift trawl (70) |
| Fishing | Cooking | raw fish, one per cook |
| Cooking | Fabrication | **fish oil** (Cooking 10: one raw fish makes two) goes into the torch, drive unit, servo actuator, spreader and lance |
| Fabrication | Cooking | **fish tins** (Fabrication 10: one scrap makes four) for the tinned dishes |
| Cooking | combat | healing, 30 up to 690 a bite, scaling with the 10 life per level a character has |
| Fabrication | combat and implants | armour, a blade, and power packs (a full implant charge each) |

Loop that makes you move between skills: Salvaging 20 → panel cells → Fabrication 20 power packs → (with Cooking 10 oil) Fabrication 30
cutting torch → Salvaging 30. Fishing 20 needs the Fabrication 20 net; Fishing 30 the Fabrication 30 pot.

## Salvaging (4 beats a turn; 118 h to 99, was 249 h)
| Level | New | Tool | Gives | Where today |
|---|---|---|---|---|
| 1 | Slag heap, service truck | pry bar | scrap steel | placed |
| 5 | Cable spool, combiner box; tractor | pry bar | copper wire; scrap steel | placed |
| 10 | Combine harvester | pry bar | scrap steel (30 XP) | placed |
| 15 | Derailed wagon (46 XP, 70-92%); coke slag (38 XP, 75-95%) | pry bar | scrap steel; spring steel | placed |
| 20 | Stacked panels (moved here from 10) | pry bar | solar cell | placed |
| 30 | Gearbox pile | **cutting torch** | gear set | **not placed** |
| 40 | Armoured hulk | torch | armour plate | not placed |
| 50 | Crane carcass | **hydraulic spreader** | servo motor | not placed |
| 60 | Substation cabinet | spreader | capacitor bank | not placed |
| 70 | Dead transformer | **thermal lance** | coil winding | not placed |
| 80 | Server stack | lance | logic board | not placed |
| 90 | Turbine casing | lance | turbine blade | not placed |
| 99 | Sealed hulk | lance | sealed core (capstone input) | not placed |

Why the duplicates exist: slag heap and service truck, cable spool and combiner box have the same numbers; they are the same rung in
two regions (the junction and the west). Methods that are never the best XP are kept for the item: the tractor (scrap at 5),
the coke slag (the surest scrap, 75-95%, for a Fabricator short of it) and the derailed wagon wins on XP at 15-19 and is the only spring steel.

## Fishing (4 beats; 118 h to 99, was 290 h)
| Level | Spot | Tool | Raw fish | Where today |
|---|---|---|---|---|
| 1 | Fishing spot | hand line | canal fish | placed |
| 5 | Eel run | eel trap | eel | placed |
| 15 | Deep water | hand line | mudcarp | placed |
| 20 | Silt shoal | **fish net** | silverfin | not placed |
| 30 | Lock pool | **cage pot** | ditch crab | not placed |
| 40 | Outfall | cage pot | sluice catfish | not placed |
| 50 | Flooded underpass | **longline rig** | underpass pike | not placed |
| 60 | Settling basin | longline rig | lamp eel | not placed |
| 70 | Cooling pond | **drift trawl** | pond ray | not placed |
| 80 | Flooded atrium | drift trawl | old sturgeon | not placed |
| 90 | Tide gate | drift trawl | brinefin | not placed |
| 99 | Sunken trench | drift trawl | trench ray | not placed |

## Cooking (3 beats; 59 h to 99, was 163 h, and the fish it needs fell from 621 h to 98 h)
Plain dishes: one raw fish each, burning for 10 levels after they open (30% at the start), no burn from the level in the table
"Stops". From Cooking 10 the fire also renders **fish oil** (2 from 1 canal fish). From 25 a **tinned** dish adds a fish tin: no
burn, 25% more healing, XP 4 lower so the plain dish wins once it stops burning.

| Level | Makes | Heals | Burns until | New thing |
|---|---|---|---|---|
| 1, 5, 15 | canal fish, eel, mudcarp (50 XP, was 40) | 30, 50, 80 | 11, 15, 25 | (as before) |
| 10 | fish oil | | | feeds Fabrication |
| 20 | silverfin | 110 | 30 | |
| 25 | tinned silverfin | 138 | none | needs Fab 10 tins |
| 30 | ditch crab | 145 | 40 | |
| 40, 45 | sluice catfish; tinned | 190; 238 | 50; none | |
| 50 | underpass pike | 245 | 60 | |
| 60, 65 | lamp eel; tinned | 310; 388 | 70; none | |
| 70 | pond ray | 385 | 80 | |
| 80, 85 | old sturgeon; tinned | 470; 588 | 90; none | |
| 90 | brinefin | 570 | 99 | |
| 99 | trench ray | 690 | none | capstone dish |

## Fabrication (4 beats; 50 h to 99, was 79 h, and the salvage it needs fell from 746 h to 134 h)
Training line (the XP-best recipe from each level; two gathered units a turn at most): eel trap 5, welding mask 15 (now 1 spring + 1
wire, 100 XP), power pack 20, riveted vest 25, drive unit 30, armour vest 40, servo actuator 50, plate helm 55, heavy cell 60, field
coil 70, logic module 80, vibro blade 90. Beside it the **tool recipes**, deliberately lower XP so nobody trains on them: fish net
20, cutting torch and cage pot 30, hydraulic spreader and longline rig 50, thermal lance and drift trawl 70. At 99 the **Fabricator's
apron** (logic module, field coil, sealed core) is the capstone.

| Level | Recipe | Takes | XP |
|---|---|---|---|
| 1 | shiv; nails (15) | 1 scrap | 15; 10 |
| 3 | nail gun; charge cell | 2 scrap + 1 wire (was 3 + 2); spent cell + 2 wire | 45; 25 |
| 5 | eel trap | 1 scrap + 2 wire (was 1 + 3) | 75 |
| 10 | fish tin (4) | 1 scrap | 30 |
| 12 | pipe length | 2 scrap | 60 (was 40) |
| 15 | welding mask | 1 spring + 1 wire (was 2 + 2) | 100 (was 110) |
| 20 | fish net / power pack | pipe + 3 wire / solar cell + wire | 80 / 105 |
| 25 | riveted vest (armour 10) | spring + wire | 110 |
| 30 | cutting torch / cage pot / drive unit | power pack, pipe, oil / 2 pipe + 3 wire / gear set + oil | 100 / 100 / 116 |
| 40 | armour vest (armour 22) | armour plate + spring | 124 |
| 50 | spreader / longline / servo actuator | drive unit, plate, pipe, 2 oil / drive unit, pipe, 4 wire / servo + oil | 120 / 120 / 134 |
| 55 | plate helm (armour 14) | armour plate + gear set | 139 |
| 60 | heavy cell | capacitor bank + wire | 144 |
| 70 | lance / trawl / field coil | heavy cell, actuator, pipe, 2 oil / actuator, 2 pipe, 4 wire / coil winding + gear set | 150 / 150 / 156 |
| 80 | logic module | logic board + wire | 168 |
| 90 | vibro blade (accuracy 14, damage 18) | turbine blade + wire | 182 |
| 99 | Fabricator's apron | logic module, field coil, sealed core | 120 |

Dead methods, handled: **nails and charge cells** are never the best XP, and are meant to be: they are ammunition and implant
charge. **Pipe length** is now an input of every tool, so it is wanted at 12 and again at 20, 30, 50 and 70. **Eel trap** stays the best
XP until 14 and is also a tool. **Coke slag** is the surest scrap rather than the best XP.

## Measured feed (`grind.md` has the before and after for every skill)
Cooking asks Fishing for 98 h against 59 h of its own (1.7), plus 4 h of Salvaging and 3 h of Fabrication for tins. Fabrication asks
Salvaging for 134 h against 50 h (2.65). Both were 3.8 and 9.4. The sim costs a gather at the chance it has where it opens, so real play is
better than these figures. Tools and the supplier's own level are still not in the measure.

## Placement
Every source above Salvaging 20 and Fishing 15 (`content/data/objects/salvage_tiers.toml`, `npcs/fishing_tiers.toml`) now stands on a map
(placed 2026-12-21 as scene nodes in `client/areas/`, exported to `content/maps/`). Positions are **placeholders**: tiles were chosen by
script for free, level ground of the right region, and not looked at in the editor. Move one by editing its node (`Salvage_<key>` /
`Fish_<key>` under `Objects`) and re-exporting (`maps.md`). Tile = x, y; north is +y.
- Salvage, west along the Line: gearbox pile 30 (-270, 25), armoured hulk 40 (-420, 20), crane carcass 50 (-520, 20), sealed hulk 99 (-574, -46, the far end).
- Salvage, east: substation cabinet 60 (330, 20, dead highway), dead transformer 70 (399, 30, outer streets), server stack 80 (464, 31, Pleasant Acres), turbine casing 90 (530, 20, end of the road).
- Fishing on the canal: silt shoal 20 (100, 10), lock pool 30 (180, 10), outfall 40 (260, 10), flooded underpass 50 (330, 10).
- Fishing on other water: settling basin 60 (25, 101), cooling pond 70 (232, 114), flooded atrium 80 (510, 95), tide gate 90 (566, 60), sunken trench 99 (-75, 110, west river).
- The models are borrowed (scrap heap, wreck truck, combine wreck, cable spool, panel stack, rail wagon; deep water, eel run), so the art for the
  later rungs is a stand-in until the user judges the look.

## What to try (playtest)
1. `::setlevel salvaging 20`, walk west to the stacked panels, salvage: **solar cells** arrive. At level 19 they refuse you.
2. `::setlevel fabrication 20`, workbench: **Power pack** (solar cell + wire) and **Fish net**. Use the pack from the bag: it charges an implant to full.
3. `::setlevel cooking 10`, cookfire: **Fish oil** from one raw canal fish. `::setlevel fabrication 30`: **Cutting torch** needs a power pack, a pipe length and one oil.
4. `::setlevel cooking 25` and `fabrication 10`: make fish tins, then **Tinned silverfin** (needs a raw silverfin, so `::item item.raw_silverfin`).
5. `::setlevel fabrication 40..90` with `::item` for the parts: check the armour vest, plate helm and vibro blade wear and feel right against a feral dog.
6. Compare the Skills window ladder per skill: every rung should be a place, a tool or a dish, with no gap over ten levels.
7. Feel check: is 118 h to a gathering 99 right? One column sets it (`xp` of each tier; the table above).

## Tuning knobs
XP of each tier is the pace; the `[80, 95]` chance is the feed ratio; cooking `xp` against the fish's is the Cooking feed;
inputs per recipe are the Fabrication feed. Item `value`s are about 1.4 times the inputs, so making pays a little over selling the parts.
