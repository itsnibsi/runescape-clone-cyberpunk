# The Dead Tower (paper design)

All names are placeholders. **Footing** (the town: it sits at the foot). **Concord** (the tower: a cheerful brand
for a building that failed its residents). Pictures: `plan.png` (ground, in tiles), `skyline.png` (before and after).

## Hook
One huge, symmetrical, dead arcology fills the horizon. You live in the camp at its foot. You go in, strip it and
haul things home, and the town comes back because of what you carried: lights, people, shops, and then, floor by
floor, the windows of the tower itself. **The town is your progress bar, and you can walk around in it.**

## Core loop
- **30 seconds:** click a wreck or a shutter; salvage turns tick; something drops into the 28-slot bag. A drone
  comes over: fight it, or step back. Keep stripping or move to the richer node deeper in.
- **10 minutes:** one run. Pick a need off the build board, take food and tools, go in, fill the bag, decide
  whether to push deeper, walk out, hand it in (or craft it first), see the board tick up.
- **3 hours:** finish a town stage. Something visibly changes, someone moves in, a shop or station opens, a new
  part of the tower becomes reachable, and the next board needs things only found there.

## First 30 minutes
| Min | What happens |
|---|---|
| 0-1 | Dusk. One barrel fire, four shacks, and the black tower above them. Reeve: "Lamp's out. Wire's in there." |
| 1-3 | Salvage two wrecks outside the gate (scrap steel). No fight, no menu lesson beyond the hover cursor. |
| 3-5 | The build board: **Lights** needs steel, copper wire, spent cells. Three lines, three places. |
| 5-8 | Through the Concord gate. A recorded welcome plays to an empty hall. Copper behind the east shutters. |
| 8-11 | First slag rat, then a second. You are hurt and have no food. That is the reason for the next part. |
| 11-15 | West to the moat: fish, cook on Sutter's fire. First meals in the bag. |
| 15-18 | Workbench: make nails and a charge cell from what you hauled. First Fabrication level. |
| 18-22 | Back in, to the Cell room. A sweeper machine patrols; learn its swing, or wait it out and slip by. |
| 22-24 | Hand in the last of it. |
| 24-25 | **The lamps come on** down the street, one at a time, and one band of tower windows answers. |
| 25-28 | Sutter opens a proper stall. Ibby arrives with a cart, drawn by the light, and wants water. |
| 28-30 | New board: **Water** needs pipe and a servo motor, and the pumps are flooded and guarded. |

## Skills: every one feeds the town
These are the nine skills already in `content/data/core/stats.toml`. No new skill for the slice.

| Skill | Takes from | Gives to |
|---|---|---|
| Salvaging | pry tools made by Fabrication | raw metal, wire, cells for the board and the bench |
| Fabrication | salvage, motor parts from fights | the parts the board asks for, tools, weapons, fish traps |
| Fishing | traps and rigs from Fabrication; the moat opens wider when Water is restored | raw food; oil for lamps |
| Cooking | fish | health for runs; **meals the board asks for, because new residents eat** |
| Attack | weapons from Fabrication | motors and boards off broken machines |
| Strength | weapons from Fabrication | the same, plus forcing jammed shutters that open shortcuts and rich rooms |
| Defence | plate from salvage | survives the hot rooms (pumps, cells) where the best parts are |
| Ranged | nails and nail gun from Fabrication | drops drones for cells and optics that melee cannot reach |
| Constitution | trained by dealing damage | longer runs, so bigger hauls |

Later skills join only with a town need: Farming (grow decks), Electrical work (floor power). Not now.

## The town rebuilds
One int var, `town stage`, plus a delivered count per board line. Hand in any amount at any time; nothing is lost
to partial hand-ins, nothing decays, nothing is raided. A stage completes when every line is full.
Amounts are first guesses, to be tuned in play.

| Stage | Board asks for | What you see | What you get |
|---|---|---|---|
| 0 Camp | nothing | barrel fire, 4 shacks, dark street, dark tower | bank crate, workbench, cot |
| 1 **Lights** | 30 scrap steel, 60 copper wire, 10 spent cells | street lamps, lit windows, 1 tower band | Sutter's stall, Ibby arrives |
| 2 **Water** | 8 pipe lengths, 2 servo motors, 10 cooked fish | tank fills, pumps thump, green boxes on sills, washing lines | clinic room with Quill, better fishing spots |
| 3 **Market** | 40 planks, 10 charge cells, 4 gear sets | stalls roofed, sign lit, five new people, a dog | general store that buys salvage, better tools for sale |
| 4 **Lift** | 2 drive units, 4 capacitor banks, 6 logic boards | a car crawls up the tower's face; cables live | ride straight to floors 2-3; Latch joins |
| 5 **Beacon** | 1 sealed core from each of floors 2, 3, 4 | the crown lights; the whole tower reads as inhabited | floors 5+, and the question of who else saw the light |

Rule: **every stage changes (a) the skyline or street, (b) who is there, (c) what you can do.** A stage that only
raises a number gets cut. Hand-ins also pay XP and Scrip, so hauling is never a pure loss against selling.

## Floor 1: the Concourse
Ground level inside the walls, 56 x 44 tiles, mirrored east and west. Symmetry is the map: once you know one wing
you know the other's shape, and what differs tells you what happened.

| Room | Holds | Danger | Story detail |
|---|---|---|---|
| Gate hall | two ticket-gate wrecks (steel) | none | the welcome recording, the visitor counter still counting |
| Atrium | dead fountain, planters (planks), benches | a sweeper on a loop | a mural of the building, every window lit |
| West arcade | shop shutters: tins, rag, wire | slag rats | "Closing early today" on every door |
| East arcade | mirror of the west: fittings, copper | slag rats, a feral dog | one shop barricaded from inside |
| Pump hall (NW) | pipe, servo motors | two sweepers, wet floor | maintenance log, the last entries in one hand |
| Cell room (NE) | spent cells, capacitor scrap | drones (Ranged shines) | amber lamps still cycling |
| Core | lift shaft and stair | a warden machine before the stair | the lift directory: floor names, some scratched out |

Machines telegraph (a wind-up, then a heavy blow), so stepping away is a real answer. Nodes empty and refill, so a
run is a route, not one tile.

**Later floors, one line each:**
2 Homes: flats still furnished, tenants' systems still obeying dead owners.
3 Grow decks: farms gone to jungle; seeds, food, things that eat both.
4 Works: fabrication halls that still run at night; rich and loud.
5 Care: a medical floor that wants to treat you.
6 Records: cold server halls; why Concord emptied.
7 Crown: the owners' floor, and the beacon.

## Danger, death, reward
- **Reward rises with depth and height**; so do damage and distance from the bank. Every room is a choice between
  one more item and the walk home with 28 slots and a shrinking food supply.
- **Death** uses what is built: you wake at the clinic, your bag waits in a recovery cache for 15 minutes, and the
  clinic bills the bank. Worn gear stays. Town progress and handed-in goods are never lost.
- **Reward** is three things at once: XP, items with a use, and a town that looks different.
- The town and gate hall are safe zones. Nothing follows you home.

## Characters
| Name (why this placeholder) | Who | Wants | Tone |
|---|---|---|---|
| Reeve (an old word for a village steward) | runs the board and the ledger | the town counted, fed and lit | dry, tired, exact |
| Sutter (a sutler sold food to armies) | cook, first stall | customers, then a real kitchen | warm, gossips |
| Ibby (short, sounds like a kid's nickname) | young tinker who arrives with the light | to open the machines and see | fast, reckless, funny |
| Quill (a pen: keeps records) | medic, arrives with water | to know what made the tenants leave | serious; carries the drama |
| Latch (what a climber opens) | went higher than anyone, will not say how high | the lift, and not to go up alone | guarded; arrives at stage 4 |

Satire comes from Concord itself: the still-cheerful announcements and resident notices.

## Why it is fun, and where it could be boring
**Fun:** every haul has a visible purpose; "one more room"; the skyline as a trophy; one dense place where you
learn every corner; story found in the building rather than told in the town.

**Honest risks:**
- **The board is a shopping list.** If it is only "bring 60 wire", it is a chore with a nice payoff. Counter: short
  boards, mixed sources, and each stage adds one new place or enemy, not just bigger numbers.
- **Salvaging is click-and-wait.** Counter: drones interrupt, nodes run dry, shutters need force. Unproven.
- **Combat is thin** (two or three enemy kinds will feel so within an hour). Telegraphed swings help; playtest it.
- **Symmetry can read as copy-paste.** Each mirrored room needs one large thing its twin does not have.
- **After stage 5 the sink is gone.** A later problem; do not design repeating upkeep to hide it.
- **The walk home** can turn tedious. The lift fixes it at stage 4, so floor 1 must stay short to cross.

## Smallest playable slice
The plan's ground level only: town, moat, the Concourse, **stages 0 to 2**, rats, sweeper and drone, five
characters minus Latch. Success test: the player wants to see what the next stage does.

**Content only (TOML, Luau, maps, models)**: the map; salvage nodes and fishing spots; rats and drop tables;
recipes; shops; safe zones; hand-ins (`exchange` plus `set_var`); the board as a conversation, mirrored in the
quest journal; dialogue; gated shutters (`level_of`). Death, cache, bank, combat, abilities and Ranged exist.

**Needs engine work:**
1. **Things that appear.** Objects have `cleared_by` (gone once a var is set). Need "shown from stage N, gone at
   stage M" for objects, including collision. Shared, server and client; risky (protocol): tests first.
2. **People who move in.** The same var condition on placed NPCs, which have none today.
3. **A skyline.** A client backdrop of the tower, visible from the town, with window bands switched by the synced
   var. New client work, and the most important picture in the game.
4. **Lights that switch.** Likely covered by item 1 (swap a dead lamp model for a lit one); check at play distance
   and frame rate before building anything more.
5. **A wind-up you can see.** Scripts can already delay a blow (`wait_ticks`); a ground marker or pose is client work.

Unchecked: how the drone (hovering, reachable only by gun) behaves with today's reach rules; upper floors in the
camera (not needed until floor 2). Not for the slice: a build-board window, new skills, floor resets, instances.
