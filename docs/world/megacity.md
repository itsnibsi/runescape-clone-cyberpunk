# The megacity prototype

A district of the City as it would stand after the collapse, built to be judged in the workbench. It is a proposal: nothing
of it is in the game. Names are placeholders for the user.

## Look at it
```
python tools/world/megacity.py
blender --background --python tools/blender/megacity_kit.py -- client/models/drafts/megacity
godot --path client res://workbench.tscn -- --set=megacity.json
```
Add `--view=east,south,yaw,pitch,distance --up=2 --shot=<absolute.png>` for a picture without a hand on the mouse.
The plan drawing is `megacity-plan.svg` (north up, pink ticks show which way a front faces).

## What stands there
Founders Road (two lanes each way) crosses Cistern Street, with Kiln, Slag and Lath lanes behind the blocks. North-west: a
street wall of shops with flats over them. North-east: a gutted tower people still live in, and one working corporate tower.
South: container housing, a shop row, a substation behind its fence, shacks on the cleared lots. West: a viaduct with a
market between its piers; its spans over Founders Road and at the south end have come down. Beyond: ruined blocks and dead
megatowers.

## The rules it is checked against
`tools/world/megacity.py` holds the layout and fails (exit 1) when one is broken. The numbers are at the top of the file.
- Solid things do not overlap; nothing but wrecks, rubble and barriers stands in a carriageway.
- Every wreck leaves at least 3 m of lane each way.
- Buildings face a street or footway. Fronted things (terminal, bench, billboard) have room in front.
- Street lamps stand on a footway behind the kerb, arm over the road, 18 to 30 m apart; nothing stands on a crossing.
- Wires run pole to pole along one side of a street, spans of 40 m at most, 5.5 m over roads and 4 m over footways, never
  through a building. Every lived-in building has a drop from a pole, from its own side of the road where there is one.
- Every pool of light has a fixture: the set's lights are generated from the lamps, shopfronts and signs.

The ground (lanes, markings, kerbs, footways) and the wires are built from the same data, so they cannot drift from it.

## Not done
- Nothing is in the game: the game's maps are square tiles with one height, so the viaduct deck, balconies and walkways are
  scenery there, and roads turn only at right angles.
- No people, vehicles that move, rain, interiors or collision.
- Far-off blocks repeat four models; more variants before any of it ships.
