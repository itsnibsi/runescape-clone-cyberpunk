# The City: 1. Roads, rail and walking (proposal)

Sheet: [1-layout.png](1-layout.png). Then [2-buildings.md](2-buildings.md) and [3-traffic.md](3-traffic.md).
Drawn and checked by `python tools/world/city_plan.py`. Nothing is built from it yet. Names are placeholders.

## The idea
The district is a walled island about 195 × 163 m. A ring road runs round the inside, two streets cross in the middle,
and the Line arrives from the west and stops. Nothing runs off the edge of the map, so nothing has to vanish.

## Rules of the layout
| Rule | What it fixes |
|---|---|
| The Line ends at buffers in its own station, before any road. No road, pylon or pier meets the track | Pillars in the track, trams driving on the street |
| Every street ends on another street | Streets ending into nothing |
| No expressway over the streets. The only thing overhead is the monorail, on pylons in the median or the kerb strip | Beams through the track, a cluttered middle |
| Roads are crossed only at signalled zebras | Walking through cars |
| West of the wall is land (the Fringe, not built yet). No water | The waterfront that should not be there: the world plan has no sea here |
| One ground surface. The district's model draws it, and the map squares draw none under it | The striped flicker at your spawn |
| Every footway and court is walkable and reachable from the station (checked cell by cell) | "There is no pathing from here" |

## Zones on a footway (4 m)
Kerb strip (0.8 m): lamps, signal posts, pylons. Walking zone (2.5 m at least): nothing at all. Frontage strip: stalls,
benches, vending, only against a building. An object that fits no zone does not go in.

## What the plan costs
- The current district (expressway, viaduct market, tunnel gates, quay) is replaced. Its blocks, vehicles, stalls and
  shop signs are reused.
- New models: ticket hall, Transit Authority, Exchange, bathhouse, corner stores, clinic, tailor's yard, scrap yard,
  market canopy, platforms, the wall and its gate arch.
- The district reaches game tile x 1091 and y −35 to 128, inside City squares already laid out for it in the world plan.

## Choices for you
0. **Where this stands in the world.** The world plan puts City Central, the terminus, at square (17,0); this one is at
   square (14,0), where today's district is. Recommended: keep it here and call it the City's west station, with City
   Central further east later.
1. **The expressway.** Recommended: leave it out; it caused most of the mess. It can return later as scenery behind the
   north wall, where nobody can stand.
2. **Two lanes per street** (one each way). Recommended: short crossings, readable traffic. Four lanes on Founders Road
   would look busier and take longer to cross.
