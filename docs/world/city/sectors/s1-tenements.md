# Sector 1: the tenements (brief)

Plan: [s1-plan.png](s1-plan.png), drawn and checked from `tools/world/sectors.py` (the same numbers the build will use).
Register line: [axis-2-buildings.md](../axis-2-buildings.md) (S1). Every name here is a placeholder; the user decides names,
tone. **Landmark chosen (2026-12-21): C, the Lantern Stair**; A's notice board stays as the head-wall prop, B is dropped.
Built (2026-12-21): the stair, the court clearing, every prop in the plan with its own model (scanner post, street washer, standpipe,
planter under a grow lamp, hover bike, crate stack, notice board, caged lamp, court-mouth frame) and the existing stalls, benches,
bins, generators and terminals, all in the game and as a set on the workbench: `--set=sector1.json`. Judged in play: pending.

## What it is
Four slabs, 17 by 84 m and 67 to 112 m tall, with three 9 m courts between them, north of the north ration arcade. The
courts open south onto the arcade street and stop at a head wall in the north. This is where the state houses the households
it is proud of: closest to the axis, on the north (money and care) side. The state built the slabs; the people built
everything in the courts. Pillar 3: this is the City at the scale of a person, not of the Spire.

## The three courts
| Court | Mood | What is in it | Who you meet |
|---|---|---|---|
| **C1 the Wash Court** (west, nearest the gate) | Damp, domestic, loud with machines | Four coin-and-token street washers, laundry lines across, a standpipe, the barber's door (Close Shave), a bench, a few planters | Laundress, off-shift clerk, the barber's customers |
| **C2 the Stall Court** (middle) | The market: steam, amber, haggling; the City's busiest place at night | Food stalls west, parts stalls east, shared generators, benches, a terminal, the head-wall notice board, the landmark | Stallholders, courier, patrol passing through |
| **C3 the Allotment Court** (east) | Quiet and green under grow lamps; the best-kept place in the City | Rows of planters, a standpipe, benches, parked hover bikes, chalk games | Tenant, errand kid, an elder on a bench |

All three have an Authority scanner post at each side of the mouth (a soft double tone as you pass: the state is counting)
and keep a 3 m lane clear down the middle. Props sit against the walls. 75 things in all (`sectors.py` lists them).

## The three technology layers (the art is the contrast)
- **Dead:** the top third of every slab is dark and sealed; the state stopped lighting it. Broken signage, dry cooling fins.
- **Repaired:** everything in the courts: shared generators, hand-wired lamps, tarps, patched pipes, laundry on every wire.
- **Functioning:** rare and clean. The scanner posts, the housing terminals, the stall-side payment readers.

## Light, palette, sound
- **Light:** warm caged work lights in pools with dark between (amber, the human layer); cold white-cyan only at scanners
  and terminals; acid green only from the grow lamps in C3; magenta only bleeding in from the arcade at the courts' mouths.
  From the street the courts read as lit slits between dark walls.
- **Palette:** charcoal and steel walls, rust and dusty green in the details; 70/20/10 as `art-direction.md`.
- **Sound** (each court its own bed, 3D, quiet at the mouth and louder inside): C1 spin drums, dripping water, a radio
  between stations; C2 sizzle, murmur, generator hum, a stall jingle now and then; C3 grow-lamp buzz, wind in leaves,
  children, a bike idling. Night is busier; the deep night is the sweeper and the hum.

## People and the day
About 14 server-side people (shown by the server, never faked): 6 in C2, 4 in each of the others, plus the existing tenant
and errand kid. New kinds: stallholder, laundress, courier, off-shift clerk, elder, and a patrol that walks through. Dawn:
shift change at the mouths. Day: quiet, laundry. Evening: C2 fills. Night: C2 at its peak. Deep night: nearly empty.

## Skills it feeds (pillar 1)
Food stalls buy cooked food and sell raw; parts stalls buy made parts and sell salvage (cooking, fabrication and salvage
exist today). The allotments are where a growing skill would feed the food stalls if one is added (`design/skills.md`).
The barber is where character customization lands (plan step 11). Prices are for economy tuning, later.

## The landmark: C, the Lantern Stair (chosen)
| Option | What it is | For | Against |
|---|---|---|---|
| **A. Notice Wall** | The head wall of C2 covered floor to roof in layered housing notices, fines and ads | Cheap; the satire pillar; a quest hook | Only seen from inside C2 |
| **B. Cistern on legs** | A rain-catch tank on a steel frame in C2, with a queue | Water is a resource; a good silhouette | Blocks the court's middle |
| **C. Lantern Stair** | A hand-built stair-gantry up the face of slab C, lamps on every landing, flats hung off it | The strongest silhouette; the human layer climbing the cold slab; lit amber up the wall | The biggest model |

**Chosen: C**, with A's notice board kept as the head-wall prop. The stair is what you remember the sector by and it carries
the repaired layer up the wall. Built as `lantern_stair` (8 flights of 5.2 m, 9 landings, lanterns, household shacks on the
middle landings), on slab C's court face, 2.8 m out and 11 m along, clear of the lane and both lobby doors.

## Reference sheet (touchstones only: nothing copied; each says what to take and what to leave)
| Reference | Take | Leave |
|---|---|---|
| Kowloon Walled City (photographs, Greg Girard, *City of Darkness*) | Hand-built additions on a state's concrete, cable bundles, light wells, signs stacked up a wall | The danger and decay as the main note |
| Hong Kong wet-market lanes | A lane that is also a shop, stall awnings meeting overhead, a clear middle | Its density; we keep a 3 m lane |
| Mumbai chawl courtyards | A shared court as the household's front room: washing, water, the elder on the step | Realism of hardship as spectacle |
| Park Hill and the Barbican (brutalist estates) | Slab discipline: repeating bays, strong shadow, decks joining blocks | Their clean, preserved finish |
| Soviet courtyard allotments (khrushchyovki) | Planted strips in the shade of slabs; benches; pride in small plots | Drabness as the whole mood |
| **Stray** (BlueTwelve) | Warm bulbs and tarps against cold structure; scale told by small things | Its clean sci-fi surfaces |
| **The Ascent** (Neon Giant) | Layered signage and stall density | Its hyper-detail; ours stays readable |
| **Cloudpunk** (ION LANDS) | Ads above, people below, light in the rain | Neon as the base colour |

## New models (pipeline step 6; one first, shown in the game before the rest)
Scanner post, street washer, standpipe, planter with grow lamp, hover bike, crate stack, notice board, laundry line set,
the court-mouth frame, and the landmark. Existing: food and parts stalls, generator, bench, bin, terminal. Each is a module
of `tools/blender/axis_kit.py` from the reference table above, with a silhouette that reads at game distance, and goes
through `placement.rs` before it counts as done.

## Checked
`python tools/world/sectors.py` (0 faults): everything in its court, the lane clear, nothing in anything or in front of a lobby
door; a flood fill from the street with 0.6 m of body clearance reaches all open court ground (a planner's accessibility
check); and the sight down each lane (84 m, 82 m, 84 m: the courts read as long views). It also writes `sectors.geojson`
(plan metres, x east, z south) with layers slab, court, thing, landmark and shop: open it in QGIS (free) to measure, filter
or overlay, with no custom code. After the build, `server/tests/placement.rs`: walkable, solid, not overlapping.

## Quest seeds (for plan step 8; not decided)
The meter that will not stop counting a household's water; the notice that fines a tenant for their own lamp; the errand
kid who needs a part for the C3 grow lamps. The user's call when we reach quests.
