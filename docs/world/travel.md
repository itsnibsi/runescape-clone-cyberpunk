# Travel and connection

The rail line is the spine of the world and of the story: the junction's train has not come. Restoring the Line, piece
by piece, is how the world opens up. Map: `world-map.md`.

## Lines
| Line | Route (squares) | Opens | How |
|---|---|---|---|
| **The Line** (main) | Grainhold (-10,0), the junction (0,0), Pleasant Acres (7,0), Gatehouse (12,0), City Central (17,0) | in sections | the Line chain (below) |
| The Grain Spur | the junction to Grainhold, the Line's west end | early (levels 10-20) | the Grainlands' "Spur" quest |
| The Ore Line | (5,0) north to Halt Nine (5,9), then east to Windward (9,10) | mid (35+) | the Flats' "Ore Line" quest |
| The Coast Line | City Central south along x 15 to the Stack's causeway (15,-5) | mid (40+) | a City quest; the Stack's permit |

## Before trains: the Line trams
A maintenance tram runs on call between **stops**, one at each place worth a stop (decided 2026-12-13): the junction's
platform, the cokeworks and Pleasant Acres so far. Free and open to everyone from the start, with no quest and no item.
Every stop looks alike and says so: a platform with a canopy, benches and lamps, a sign that says LINE and the stop's
name, and a **departures board**. Read the board, pick a stop, and a tram pulls in, opens its doors, takes you there along
the real rail at three times running speed (slowly out of and into the stops), and lets you out on the platform. You see
the world pass and take no orders on the way. Each platform is dressed to its place (rust at the junction, coke dust at the
cokeworks, swept paint at Pleasant Acres) and has someone working it and people waiting. A tram now and then runs past
empty, so the track is seen in use. More stops go wherever a place has enough value or purpose: one board object, one
platform object and their placement on the track. A cut in the track leaves the stops past it off the board.
**Stops are found on foot** (decided 2026-12-13, like lodestones): a stop is a destination only once the character has
stood within 4 tiles of its board, riding does not count, and the board is a transit map (`ui/departures_panel.gd`): one
rust-orange route, level or bending at 45 degrees, a ring at each stop, "you are here" on this board's stop, and unfound
stops and the stretch of line leading to them dimmed, labelled "not visited yet" and not clickable. Saves from before it know every stop (`known_stops` null, schema 15).

## The Line chain (story spine)
1. The light up the line (Rust Belt): who is sending the trams (a story, not a gate; to be written).
2. The Spur (Grainlands): clear the line west; Grainhold's station reopens.
3. Pleasant Acres: the residents' association owns a level crossing and wants a fee, or a favour.
4. Gatehouse: the City will not let the junction's cargo through without a permit nobody issues.
5. End of the Line (City): the Line Company wrote the junction's scrip off years ago.
6. The first train: **the player decides** how the junction answers: the junction takes over the Line, or it is sold
   to the City's Line Company (decided 2026-12-09). The choice lasts: it changes who runs the stations, the fares, the
   Salvage Union's and the Line Company's standing with you, and later quests along the Line. Either way a train runs
   between the junction and the City as a world event. Trains join the trams; the trams stay.

## Roads, ferries, caravans, the metro
- **The ring road** (`+`): the old orbital highway, on foot. The Backroads live along it (`regions/backroads.md`).
- **Ferries** (`:`): from Silt (2,-6) along the coast to Last Light (-8,-6) and the Stack's sea gate (17,-9); a fare in
  scrip, unlocked by a Shallows quest.
- **Caravans**: across the Flats between Halt Nine, Windward and the reservoir; ride along as a guard (a short
  combat event on the way) or pay.
- **The Deep Line**: metro stations unlock once each, then link to each other (`regions/deep-line.md`).
- **No free teleports.** A "home" return to the last clinic you used, on a long cooldown, is the only one.

## Far landmarks (the honest skyline)
A far landmark is a real place, drawn on the horizon **at its true bearing and distance**, so it grows as you approach
and becomes real geometry once its squares are streamed in. Data proposal: `content/data/landmarks.toml`, one entry
each with `key`, square position, a silhouette scene, its height, the distance it shows from, and lights.

| Landmark | Square | Silhouette | Seen from |
|---|---|---|---|
| The City skyline | (17,1) | towers, spires, a dome of light | east from almost everywhere |
| The Stack | (15,-8) | a stepped concrete mountain with searchlights | south-east, from the Shallows and the City |
| The radio mast | (2,8) | a thin mast, red light blinking | north, from the Rust Belt |
| The Teeth and the Dam | (1,11) | a mountain wall with a notch and a lit dam | north, from the Rust Belt and the Greenway |
| The wind farm | (9,10) | turbines, slow blades, red tip lights | north-east, from the Cul-de-Sacs and the Greenway |
| The grain elevator | (-8,-2) | a tall concrete tower | west, from the junction |
| The Mountain | (8,-2) | a dark hill with circling gulls | east, from the junction |
| The lighthouse | (-8,-6) | a lit tower sweeping the fog | south-west, from the Shallows |
| The bloom | (-10,12) | a column of pale haze, glowing faintly | north-west, from the Greenway and the Grainlands |

Built so far (`client/scripts/horizon.gd`): the City and the Mountain, on their true bearings and larger as you near
them. Their positions are constants there; the data file waits for more landmarks. Neither turns into real geometry yet.

## Death and return
A knock-out wakes you at the nearest clinic you have visited in that region (built so far: the nearest clinic placed, visited or not, with the junction's medic and Pleasant Acres' nurse as the two) (the junction's medic, Grainhold's co-op
nurse, Silt's net-loft surgeon, Gatehouse's clinic, Gate Zero's medic). The recovery cache rules are in `combat.md`.
