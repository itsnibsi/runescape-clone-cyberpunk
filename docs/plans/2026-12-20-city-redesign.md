---
status: playtest
milestone: m4
depends: []
updated: 2026-12-20
---
# The City rebuilt from a plan

Design: `world/city/axis.md` (the shape chosen since; it replaces the grid of `world/city/1-layout.md`), `axis-2-buildings.md`, `axis-3-traffic.md` (checked and drawn by `tools/world/axis_plan.py`).
Nothing is built until the user approves the layout.

## What the playtest showed, and why
| Seen | Cause | Fixed by |
|---|---|---|
| Pillars in the track | The Line runs on into Founders Road's median, where the expressway's piers stand | layout |
| Trams on the street with no track | `tram_fleet.gd` runs passing trams along the Line's row, on through the City | terminus; trams follow track only |
| Cars appear from nowhere | A lane's end wraps to its start (`city_life.gd`), 2 m inside a gate the camera sees into | closed routes |
| Traffic stands still | Drivers yield to anyone within 3 m of a lane's middle, which takes in the kerb | zebras closed on red |
| People vanish as you near | The look-only crowd hides within 16 m (`KEEP_CLEAR`) | server people only |
| Striped flicker at the spawn | The quay is drawn twice, by the district's ground model and the map squares (read from the code, not tested) | one ground |
| Huge water front | Added by me west of the City; the world plan has no water there | land |
| World map lacks the City | `world_map.gd` paints squares -1 to 8 and names five places | step 1 |
| Two boxes by the street sweeper | Not identified | the register: nothing unlisted |

## Steps
1. Independent fixes: world map takes its squares and names from content; one ground; no hiding crowd; trams only on track.
2. Grey blocks of the new layout from `city_plan.py`'s data, walked in the game. **The user judges before any art.**
3. Traffic on routes and signals timed from the server's tick; zebras close on red. Server and protocol: tests first.
4. Monorail loop and terminus platforms.
5. New building models, one first for approval, then the rest; the register's shopfronts.

## Done when
The user can walk every footway from the platform, sees no vehicle appear or vanish, and no structure meets the track.

## Log
- 2026-12-20: grid and organic layouts turned down; the full-size Axis is in grey blockout on the workbench.
- 2026-12-20: the user walked the blockout: the scale is right.
- 2026-12-20: building register and traffic plan written for the Axis; waiting for the user.
- 2026-12-20: the user took the four recommendations; the blockout has the roads and crossings of the plan.
- 2026-12-20: the first slice (gate, Procession, halls, sectors 1 and 2) marked in `world/city/axis-4-slice.md`; steps 2 to 5 apply to it first.
- 2026-12-20: the user asked for all of it at once; the whole Axis is in the game (past m4, on their say). Not ridden: monorail. Traffic is client-side looks, not server-timed.
