# Terrain height: hills, pits and bridges

Status: **closed 2026-12-11: parts 1 and 2 done, 3 and 4 moved to the backlog.** Earlier: **approved 2026-12-10 (moderate relief; dramatic may come later).** Parts 1 and 2 done (walked 2026-12-10); parts 3 and 4 not built.

## What you get
Ground that rises and falls: embankments, slag heaps you can walk up, a sunken canal with banks, quarry pits, ridges,
a mountain at the edge of the map. Cliffs too steep to walk. Bridges that stand over the water, and later ones you can
walk both over and under.

## How it works (as RuneScape does it)
- Every tile corner has a height, in steps of 0.25 m, written in the map file. Missing means flat, so old maps stay valid.
- **The server stays two-dimensional.** A tile too steep to stand on is blocked, derived in `shared::map`. No protocol or save change.
- The client draws the ground to the heights and stands everything on it: people, objects, items, labels, markers.
- Clicking tests the ray against the ground itself instead of a flat plane.
- Buildings need level ground under them; `content-check` refuses a footprint that is not.
- Water stays flat, at one height for each body.

## Parts, each playable
1. **Heights:** map format, exporter, derived cliffs, ground mesh, everything standing on it, clicking, camera.
   One test hill and one pit by the junction.
2. **Shaping:** a height marker in the area editor (raise, lower, flatten, ramp over a rectangle or circle), and
   `make_world` using it, so the land between towns gets relief without hand work.
3. **Dressing:** cliff faces, slope blending of surfaces, banks along the canal, minimap shading.
4. **Over and under:** bridges and overpasses with a walkable deck on the level above, with the deck cut away when you
   are beneath it. Uses the levels that exist.

## Checks
Tests first for cliff edges and path finding round them, the map format, and every shipped place still reachable.
Screenshots of the hill and the pit; frame time with the dev view; then you walk it.

## For you to decide
How much relief? **Recommended: moderate.** Walkable ground rolls by a few metres, pits and embankments are clear to
see, and big mountains are scenery at the edges. The alternative is dramatic climbing terrain, which makes routes longer
and the camera harder.
