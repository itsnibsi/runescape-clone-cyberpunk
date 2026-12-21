# The City: 3. Traffic, signals and trains (proposal)

Sheet: [3-traffic.png](3-traffic.png). Traffic keeps right and drives at 8 m/s (29 km/h).

## The one rule
**A vehicle is never created or destroyed where you could see it.** Each belongs to a closed route and drives it for
ever. Its position follows from the server's clock, so it is where it should be whether or not anyone was looking.

## Routes
<!-- routes -->
| Route | Path | Vehicles | Length | Lap |
|---|---|---|---|---|
| A outer ring | NW → J2 → SW → J5 → SE → J3 → NE → J4 → NW | 5 | 556 m | 172 s |
| B inner ring | NW → J4 → NE → J3 → SE → J5 → SW → J2 → NW | 4 | 556 m | 172 s |
| C north loop | J2 → J1 → J3 → NE → J4 → NW → J2 | 3 | 408 m | 159 s |
| D south loop | J3 → J1 → J2 → SW → J5 → SE → J3 | 3 | 408 m | 159 s |
| E west cross | J4 → J1 → J5 → SW → J2 → NW → J4 | 2 | 426 m | 162 s |
| F east cross | J5 → J1 → J4 → NE → J3 → SE → J5 | 2 | 426 m | 162 s |
| G bus | J2 → J1 → J5 → SE → J3 → J1 → J4 → NW → J2 | 2 | 556 m | 234 s |
<!-- /routes -->

## Who turns where
<!-- turns -->
| Junction | Car comes | Turns | Routes |
|---|---|---|---|
| J1 | from east | right | G |
| J1 | from east | straight | D |
| J1 | from north | straight | E |
| J1 | from south | straight | F |
| J1 | from west | right | G |
| J1 | from west | straight | C |
| J2 | from east | left | D |
| J2 | from north | left | CG |
| J2 | from north | straight | A |
| J2 | from south | straight | BE |
| J3 | from north | straight | BF |
| J3 | from south | left | DG |
| J3 | from south | straight | A |
| J3 | from west | left | C |
| J4 | from east | straight | AC |
| J4 | from south | left | G |
| J4 | from south | right | F |
| J4 | from west | right | E |
| J4 | from west | straight | B |
| J5 | from east | right | F |
| J5 | from east | straight | B |
| J5 | from north | left | G |
| J5 | from north | right | E |
| J5 | from west | straight | AD |
<!-- /turns -->

Corners of the ring (NW, NE, SE, SW) are plain bends.

## Traffic lights
Each green frees one approach only, so a turning car never meets another car or a walker. Between phases: 3 s amber and
2 s with everything red. Walkers get their own phase, all crossings of that junction at once (diagonals too at J1). You
can step onto a zebra only during the first 8 s of that phase; anyone already on it finishes.

<!-- signals -->
| Junction | Phases in order (green seconds) | Cycle | Cars a cycle / capacity |
|---|---|---|---|
| J1 | from west 12 → from east 12 → from north 10 → from south 10 → walk, all ways 14 | 78 s | from west 2.1/5, from east 2.1/5, from north 1.0/5, from south 1.0/5 |
| J2 | from east 12 → from north 12 → from south 12 → walk, all ways 12 | 63 s | from east 1.2/5, from north 3.6/5, from south 2.2/5 |
| J3 | from west 12 → from north 12 → from south 12 → walk, all ways 12 | 63 s | from west 1.2/5, from north 2.2/5, from south 3.6/5 |
| J4 | from west 14 → from east 14 → from south 10 → walk, all ways 12 | 65 s | from west 2.3/6, from east 3.1/6, from south 1.4/5 |
| J5 | from west 14 → from east 14 → from north 10 → walk, all ways 12 | 65 s | from west 3.1/6, from east 2.3/6, from north 1.4/5 |
<!-- /signals -->

**You and the cars.** Cars do not brake for you, because you can no longer be in their way: a zebra is closed to you
unless its walk light is on, and every car is stopped then. No more jams from standing in front of one.

## Monorail
<!-- monorail -->
426 m loop, 4 stops of 15 s, 9 m/s: one lap takes 107 s, so with 2 trains one calls at each stop every **54 s**.
<!-- /monorail -->

One direction (clockwise). The trains stay on the loop for ever: none arrives from nowhere.

## The Line
The City is the terminus. A tram arrives only along the track from the west, stops at the platform, waits, and leaves the
way it came. A service tram calls every 3 minutes and waits 40 s; your own rides use the same platforms. The trams that
pass "for life" elsewhere in the world must also start and end out of sight: they now appear 70 tiles away.

## How busy
<!-- footfall -->
| Where | How busy | Why |
|---|---|---|
| Station forecourt / J2 | very busy | every arrival crosses here into the city |
| J1, both south corners | busy | market tower, bar and arcade, the Junction monorail stop |
| Arrivals market | busy | queues for papers eat here |
| Founders Road, north footway | steady | shops and homes |
| J3 | moderate | works shift changes, East monorail stop |
| North-east (spire, head office) | quiet | private frontage, guards |
| South-east courts (utilities) | quiet | nothing to buy but scrap |
<!-- /footfall -->
