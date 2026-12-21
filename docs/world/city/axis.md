# The City as an Axis (the direction chosen, in grey blockout)

The user turned down a grid and three organic layouts, took a mirrored, oppressive axis, asked for it bigger, and asked
for this blockout. Sketches: `concept-e-*.png` (`python tools/world/city_grand.py`). Every name is a placeholder.

The Line arrives from the west through the great gate; its axis runs on as a car-free Procession through a checkpoint to
a 520 m Spire. Eight mirrored sectors of slabs, shanties between them, a 42 m wall. 384 by 600 m.

## Walk it
```
python tools/world/axis_blockout.py
godot --path client res://workbench.tscn -- --set=axis.json --walk
```
Zoomed in, the camera drops and looks up. It is massing only: no traffic, people, textures or interiors, and nothing of
it is in the game.

## Not settled
The building register and the traffic plan for this shape are proposals to judge: [axis-2-buildings.md](axis-2-buildings.md)
and [axis-3-traffic.md](axis-3-traffic.md). The part to build first is [axis-4-slice.md](axis-4-slice.md). `2-buildings.md` and `3-traffic.md` were for the grid and are superseded.
