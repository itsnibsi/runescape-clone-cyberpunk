# One landscape, and finding your way

Status: **done, tried in play 2026-12-11.** Earlier: **approved 2026-12-09** ("keep working"), with option A below; the marker is built and the landscape is generated; waiting to be walked.

## What is wrong now
The game already joins every area into one world and streams it around you. It still reads as separate blocks because
each 64 x 64 square was laid out on its own: ground changes along straight square lines, tree bands repeat per square,
clutter is spread evenly, and the canal and treelines stop dead at borders. The land is also flat and says nothing
about what happened there.

## Proposal: draw the world, not the squares
1. **Features first.** One world description holds the lines that cross it (the Line, the old road, the canal and
   rivers) as paths, and regions (woods, fields, wasteland, suburb) as shapes with ragged, blended edges.
2. **Places second.** Towns and sites are stamped on top, each with its own street plan, set back from the lines and
   joined to them. Services (bank, shop, trainers) belong to towns, not to every stretch.
3. **Dressing last.** Density follows the lines and places: thick near use, thin between. Landmarks seen from far off
   (the signal tower, the coke chimneys, the City) give bearings. A few things per stretch tell what happened, from
   `docs/world/`.
4. **One generator, then hand edits.** It writes the area scenes the exporter already reads, so streaming, collision
   and the server stay as they are. The junction town, the estate and the rail yard are kept and fitted in.
5. **Order.** First the junction to Pleasant Acres, judged in play, before any new region.

Not included: hills and slopes. They touch collision, movement and clicking, and deserve their own plan.

## Finding your way (pick one)
- **A (recommended):** a marker on the next quest step, on the minimap (an arrow on its rim when far) and over the
  thing itself; the quest script sets it. Small, and works through levels (it points at the ladder first).
- **B:** a faint trail on the ground along the walking route. Needs long-distance route finding; heavier, and it walks
  the player through the world instead of letting them read it.
- **C:** a quest journal only, with written directions. Wanted for Milestone 1 anyway, but on its own no help finding
  a manhole.

## Checks
The shipped-map walk tests, a screenshot from high above each stretch, and the user walking it.
