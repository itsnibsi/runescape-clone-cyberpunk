# The City's streets: the plan

Status (2026-12-23): **the gate square and both service streets are built**; the Procession's queues are on paper. Tone and look: `art-direction.md`, `world.md`.
Kit: `content/data/objects/city_kit.toml`, `city.toml`. Map tiles; +y is north; the axis of the City is **y 46**.

## The rule
The City is symmetrical, big, and built to process you. Three things follow:
- **Mirror the hardware** about y 46 (lamps, rails, kiosks, masts): a thing at y has a twin at `92 - y`.
- **Let life break the mirror.** Stalls, tarps, laundry, bikes and bins go on one side only, in pockets against a wall.
- **Big is empty on purpose, not empty by accident.** An open stretch needs a painted line, a repeated post or a queue
  that says why it is open. Keep the middle clear; put the rhythm at the edges.

## What is wrong now
| Street | Wrong |
|---|---|
| Gate square (x 900..956, y 27..66) | The line ends at the buffer (x 924) and then 30 tiles of bare paving to the arch (x 954): the best sight line in the City says nothing. The north side is crowded with stalls, the south is loose. The container pairs do not mirror (y 31, 37 against 49, 55). |
| Procession (x 956..1074) | Mostly works: arch, gates, monoliths, the Clerk. Loose litter and puddles are spread evenly, and the ration gates stand beside no queue. |
| North service street (y about 90..97) | No objects but two billboards, nobody. A road and a paved pavement, two lamps. |
| South service street (y about -6..2) | The same: one clerk and four commuters on blank paving under a good facade. |
| Courts (north of y 100, south of -12) | Have people and stalls; leave them until the streets are done. |

## Gate square (the sample: build this first)
Who: everyone off the Line. Officers, the warden, applicants waiting, porters, a few vendors working the queue.
Sight line: step off the tram at x 918 and look east: queue rails run to the Ministry arch, the Clerk far behind it.
```
 y66  [ministry front][shutter]        [shutter]          noodle row (keep)
 y58  mast .  . kiosk . . . . . . . . . . . . . . . . . . mast . . terminal
 y52  lamp     lamp      lamp    lamp                                    | arch leg
 y49  ====== queue rail, four lanes ====================[scanner]  -->   |
 y46  TRAM |buffer|  clear centre lane: painted arrow and lane numbers -> ARCH
 y43  ====== queue rail, four lanes ====================[scanner]  -->   |
 y40  lamp     lamp      lamp    lamp                                    | arch leg
 y34  mast .  . kiosk . . . . . . . . . . . . . . . . . . mast . . terminal
 y27  [containers]      one pocket of life: stalls, tarp, fire barrel, laundry
```
- **Queue** x 927..946: two rails a side (north edge of y 42, 44, 47, 49), one scanner at each mouth (x 947), benches behind.
  Leave a three-tile gap every eight tiles so nobody is fenced off; the centre lane stays open.
- **Masts:** a white "counting lamp" every sixteen tiles on y 40 and 52, a loudspeaker post between. Sodium stays
  in the west, by the food.
- **Lane lamps:** three posts in each lane are a `city_queue_lamp`, a cold strip bent over the line at x 929, 937, 944
  (936 in the north), with a real light (no shadow built in; the nearest
  lamps get one from the graphics setting, within its fixed count). The lanes are the brightest ground in the square; the
  sides stay dark, so heads and coats read from the tram and from high up.
- **Edges:** move the loose crates, cardboard and food crates out of the middle into the two southern corners. The north
  noodle row stays as the warm side; give the south one tarp and fire barrel at x 905, not a mirror of it.
- **Light:** cold white from the arch and scanners down the centre, amber only in the two food pockets, one red lamp at
  the buffer. The eye goes down the middle and the people are lit from the sides.

## North and south service streets
Who: porters, sweeper units, night workers on break, a sleeper: the people the Procession hides.
```
 wall   [shutter]   door  . bins . . [shutter]   standpipe   . . [noodle counter]
 walk   ...lamp..........bench.............lamp...........bench.............lamp...
 road   ====================== one cable bundle overhead every 24 tiles ==========
 walk   ...lamp....................generator......lamp..................bollards..
 wall   crates . laundry . . . . . stair head . . . . . . . vending . . . . . . . .
```
- Four **stops** a street, at x 988, 1014, 1040 and 1066, one before each facade: a lit thing with room for people,
  dark between. North stops stand against the back doors (y 104..108): the shave shop's cart, a noodle counter with a
  painted loading bay, vending under a work lamp, a barrel and a tarp. South stops are the wash, and stand by the kerb
  (y -10..-8) because the building behind, lowered for the camera, would hide them at the wall: standpipes and washing,
  the clerk's hatch with its own two rails, the boiling barrels, standpipes again.
- **The south road is held in:** asphalt y -6..2 (nobody can stand on it), a worn lane line each side, straw troughs down
  the middle between stops, and parked washing carts and crates. The walk between stops has carts, crates, pallets and a
  bench on y -9..-8, so the paving is not bare; y -11 stays clear for the commuters. South of them (y -15..-12) only
  flat things, since the lowered building hides anything tall: relaid patches, drains, puddles, steaming manholes, two
  painted bays.
- **Car lanes** are `life.routes` in `client/models/city/district.json` (south road: y -4.3 and 0.3). Nothing solid to
  look at stands within 1.6 m of a lane's middle.
- Kerbs, drains, relaid paving and lamps between the stops are the same in both; one cable bundle crosses every 24
  tiles.

## The Procession
Small work only: queues (the same rail) at the four ration gates, litter gathered at the gates, bins and vents instead
of spread evenly, and a bench row facing the Clerk at x 1056.

## The east end: where the line stops
The answer to "why does it end here" is shut, not finished. At x 1275 on the axis the rails run into the Ministry's own
way east (`city_shut_door`): welded, braced, crossed out, seal and name unlit, old notices at reading height. A buffer
stop, one length of queue rail, a shuttered `city_guard_post`, one counting lamp still burning and one dead. Two people stay: a watchman at the guard post who is still paid to guard it, and one applicant
at the queue rail whom nobody has told.

## The ring road
The outer ring is asphalt with three lane lines wherever cars drive on it (`life.routes` in `district.json`), so the four
stretches join. It stops at the service streets (y 92 and -4), which take over.

**The ring's people** are `content/data/npcs/city_ring.toml`, posed by tile in `client/life/people/poses.json`. By the pens:
a silent attendant holding a number board, and a parent sitting on the one bag with a child beside (the parent can be
talked to).

## Crossing the car roads
The roads cars run on are solid (`city_fill_*`); people cross only through the gaps at the junctions. Every gap is painted
with a worn crossing (`city_crossing*`, one tile deep, as deep as the gap) and its kerb is down. One more was opened:
straight in front of the welded door (x 1257..1266, y 43..49), the most worn of all and unlit, so the door stays the
picture. One more, as worn, leads over the south road to the water side's homes (x 1124..1129). On the east avenue at the axis (y 44..48) the only solid tile is the signal post at 1206,46. A new gap needs the footprint
split and the paint laid together.

## West, by the gate: arrivals holding
Built at x 914..961, y 63..115, north of the gate square; it feeds the queues. People come off the tram, wait in one of
three numbered pens, then walk under the wash frame (`city_decon_arch`) in the passage and follow the arrows south to
the queue's mouth. A pen is tall mesh panels on concrete feet (`city_pen_fence`), tight rows of benches, and a shell
(`city_pen_shell_*`: pale slab, an open lamp frame over the back, the number painted inside the gate so nothing hides the people, one real light). The pens stand clear of
the two shop doors behind them, with a three tile walk (y 112..114) along the fronts. Every bag stays behind in one heap
(`city_luggage_mountain`) by the intake post. **People** are placed: see "The ring's people" below.

## East, around the welded door: the dead files
Built at x 1217..1250, y 101..135 (rows of archive racks, `city_file_rack*`, aisles four tiles, two cross aisles, burn
drums, split boxes) and as single racks against the wall north and south of the door. At the far end of the rows one
window is still lit (`city_file_hatch`): collections, and nobody collects. The front row has collapsed into the open ground, one row is half emptied and one has lost its tarpaulins. West of
the files the avenue the cars use (x 1202..1211) and its two cross streets to the east road are asphalt with lines.
**The door is kept alone**: nothing tall stands
within 15 tiles of it. **People:** an archivist feeding a drum, a claimant who reads the labels along one row (can be
talked to); nobody at the hatch.

## South: where the water comes in
At x 1100..1156, between the south road and the wall: banded cisterns (`city_cistern`) and the pump house
(`city_pump_house`) against the wall, the old main on trestles (`city_water_main`) with four homes under it
(`city_pipe_home`), lanterns and washing, then a strip of earth with drip gardens (`city_drip_garden`) and valve wheels. Six beds, crowded, and by the
road in the middle a striped kettle awning (`city_lit_awning`, one lamp) so the warm band reads from across the road.
The one warm side of the ring. **People:** a pump keeper on a round of the wheels, two tenants weeding, a child counting drips,
and a grandparent on the bench by the fire (can be talked to).

## The outer ring, north-west: the impound yard
Built at x 912..972, y 256..319. The Ministry has taken everyone's
things and lost the forms; the checkpoint and the numbered doors belong to it.
- **The road** is the ring road below; the impound checkpoint sits on it.
- **The yard**: rows of painted bays (`city_yard_bay`, floor numbers `city_yard_digit_*`), about half full: dead cars, a
  stripped tram car, stacked containers, tarped lots, heaps of seized carts and signs. One number is used twice and one
  is missing. Aisles four tiles wide, a cross aisle, two lamps. The nameless pieces are drawn in batches.
- **The wall** has service doors `07` `08` `09` (`city_wall_door_*`, stencil numbers, a hood light, no real light).
- **People** (placeholders, `npc.city_yard_*`): a clerk who walks a row with a ledger that stops half way down a page; a
  claimant holding a ticket for bay 24 who stands between 23 and 25; a watchman asleep on the stool at the guard post.

## Models
- **Built for the service streets:** `city_kerb`, `city_bay`, `city_tap`, `city_shut_door`, `city_guard_post`, `city_road_line`, `city_trough`,
  `city_wash_cart`, `city_wash_stack` (the last three do not block: they stand where the road already does).
- **Existing:** `city_lamp`, `city_bollard`, `city_scanner_1x1`, `city_kiosk`, `city_terminal`, `city_screen_tower`,
  `city_bench_1x1`, `city_bin_1x1`, `city_generator_1x1`, `city_standpipe_1x1`, `city_vending`, `city_stair_vent`,
  `city_front_shutter`, `city_front_noodle`, `city_billboard`, `tarp_6`, `laundry_line`, `fire_barrel`, `cables_8`.
- **New, built for the gate square:** `city_queue_rail` (a wall), `city_lane_arrow`, `city_lane_mark_1` and `_2`
  (flat), `city_speaker`, `city_lamp_cold`, `city_queue_lamp`. `city_scanner_1x1` draws nothing (it is a spot for the district), so the
  visible reader is `city_scanner_post`, the district's own model.
- **Queue for people:** tiles x 930..946 on y 44 (south) and y 48 (north), one behind the other, facing east. The front
  is x 946.

## Build order and checks
1. Gate square: rails, scanners and markings on the axis; then masts; then tidy the edges. Picture it; wait for the yes.
2. North service street, one stop, then the other four. 3. South, mirrored. 4. Procession queues.
- Routes and stands of people already there stay walkable; the queues themselves are placed after the merge.
- `studio godot world`, `cargo test -p server --test placement`, and frame time before and after (16.6 ms budget).
