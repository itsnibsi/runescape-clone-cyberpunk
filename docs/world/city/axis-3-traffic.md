# The Axis: 3. Traffic, signals and trains (proposal)

Sheet: [axis-3-traffic.png](axis-3-traffic.png). Before it: [axis-2-buildings.md](axis-2-buildings.md). Drawn and checked
by `python tools/world/axis_plan.py`. Traffic keeps right and drives at 8 m/s (29 km/h).

> **Changed in the build (2026-12-20, your call):** traffic is mostly overhead. The streets carry 16 hover craft, not 24
> wheeled vehicles; cars, vans, haulers and barges fly in layered lanes from 17 to 260 m (`sky()` in `axis_game.py`).

## Rules
- **A vehicle is never created or destroyed where you could see it.** Each belongs to a closed route and drives it for
  ever; its position follows from the server's clock.
- **No road crosses the Procession or meets the Line.** The ring's west side stops at the arcade streets (48 m each side
  of the axis). North and south join behind the Tribunal and round the Spire circle.
- **The Spire circle is one way.** You cross it on the axis at two signalled crossings.
- **Each arcade street has a crossing at the arcade's west end**, the near way from the Procession into sectors 1 and 2.
- **Zebras are closed to you unless the walk light is on**, and every car is stopped then.

## Routes
Node names: column W, A, B, E (west to east), then n or s, then 3 ring, 2 sector street, 1 arcade street, c circle.

<!-- routes -->
| Route | Path | Vehicles | Length | Lap |
|---|---|---|---|---|
| Ring | An1 → Wn1 → Wn2 → Wn3 → An3 → Bn3 → En2 → En1 → Es1 → Es2 → Bs3 → As3 → Ws3 → Ws2 → Ws1 → As1 → Asc → Bsc → Bnc → Anc → An1 | 2 | 2254 m | 685 s |
| Ring, back | An1 → Anc → Asc → As1 → Ws1 → Ws2 → Ws3 → As3 → Bs3 → Es2 → Es1 → En1 → En2 → Bn3 → An3 → Wn3 → Wn2 → Wn1 → An1 | 2 | 1871 m | 587 s |
| North loop | Wn2 → Wn3 → An3 → Bn3 → En2 → Bn2 → Bn3 → An3 → An2 → Wn2 | 1 | 1012 m | 335 s |
| North loop, back | Wn2 → An2 → An3 → Bn3 → Bn2 → En2 → Bn3 → An3 → Wn3 → Wn2 | 1 | 1012 m | 335 s |
| North court 1 | An2 → Bn2 → Bn1 → Bnc → Anc → An1 → An2 | 1 | 547 m | 227 s |
| North court 2 | An2 → An1 → Anc → Asc → Bsc → Bnc → Bn1 → Bn2 → An2 | 1 | 723 m | 299 s |
| North works | Bn1 → En1 → En2 → Bn2 → Bn1 | 1 | 334 m | 146 s |
| North works, back | Bn1 → Bn2 → En2 → En1 → Bn1 | 1 | 334 m | 146 s |
| South loop | Ws2 → Ws3 → As3 → Bs3 → Es2 → Bs2 → Bs3 → As3 → As2 → Ws2 | 1 | 1012 m | 335 s |
| South loop, back | Ws2 → As2 → As3 → Bs3 → Bs2 → Es2 → Bs3 → As3 → Ws3 → Ws2 | 1 | 1012 m | 335 s |
| South court 1 | As2 → As1 → Asc → Bsc → Bs1 → Bs2 → As2 | 1 | 620 m | 236 s |
| South court 2 | As2 → Bs2 → Bs1 → Bsc → Bnc → Anc → Asc → As1 → As2 | 1 | 650 m | 290 s |
| South works | Bs1 → Es1 → Es2 → Bs2 → Bs1 | 1 | 334 m | 146 s |
| South works, back | Bs1 → Bs2 → Es2 → Es1 → Bs1 | 1 | 334 m | 146 s |
<!-- /routes -->

## Traffic lights
Each green frees one approach only, so a turning car meets no other car or walker. 3 s amber and 2 s all red between
phases; walkers then get every crossing of that junction at once. The capacity is a green divided by 2.2 s a car. Each of the
four mid-road crossings has its own light: 20 s to walk, then 40 s for the cars. A circle junction and the junction 23 m
behind it (An1 and Anc, and their three twins) run in step, so no car waits between them.

<!-- signals -->
| Junction | Which | Greens, one approach at a time | Cycle | Busiest approach, cars a cycle |
|---|---|---|---|---|
| 3 arms | Wn2, An3, An1, Bn3, Bn1, En2, En1, Anc, Bnc, Ws2, As3, As1, Bs3, Bs1, Es2, Es1, Asc, Bsc | 3 × 12 s, then walk 12 s | 63 s | 0.7 of 5.5 |
| 4 arms | An2, Bn2, As2, Bs2 | 4 × 10 s, then walk 12 s | 72 s | 0.8 of 4.5 |
<!-- /signals -->

## Monorail
<!-- monorail -->
1635 m loop over the ring, 6 stops (Gate north, Gate south, North, South, Works north, Works south) of 15 s, 12 m/s: one lap takes 226 s, so with 4 trains one calls at each stop every **57 s**.
<!-- /monorail -->

One direction. The trains never leave the loop. The sketch plan also had a loop round the Spire: recommended as scenery
for the state's own cars, with no stop.

## The Line
The terminus is inside the Great Gate. A tram comes in along the track from the west, waits at the buffers and leaves the
way it came. A service tram calls every 3 minutes and waits 40 s.

## How busy
<!-- footfall -->
| Where | How busy | Why |
|---|---|---|
| The Procession | very busy | every arrival, both arcades, the only straight way east |
| Arrivals hall and pass control | very busy | queues |
| Courts of sectors 1 and 2 | busy | markets and workshops, off the gate monorail stops |
| Exchange and Authority forecourts | steady | banking and permits |
| Sectors 3, 4 and 8 | moderate | homes, clinic, baths |
| Sectors 5 to 7 | quiet | guarded |
| Spire plaza, Tribunal, works | almost empty | there is no reason to be there that is good for you |
<!-- /footfall -->

## Decided (2026-12-20)
- **No road crosses the Procession**: the west road is cut.
- **Traffic is sparse**: few are allowed to drive, mostly trucks and buses.
