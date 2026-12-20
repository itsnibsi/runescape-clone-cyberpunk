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

## Walk in it
Press `V` in the workbench (or start with `-- --set=megacity.json --walk`): left click walks, `WASD` or a middle or
right drag turns, scroll zooms, with the game camera's limits (5 to 32 m, 20 to 80 degrees). Two proposals for a tall
city, each switchable to compare:
- `X` **cutaway**: what stands between the camera and you is cut away, and storeys over the line of sight are sliced off.
- `T` **tilt up close**: zooming in drops the camera towards the street and looks up (by 16 m it is the normal tilt).

At 1080p on the development machine it ran at 58 to 81 fps. Neither idea is in the game.

## What stands there
Founders Road crosses Cistern Street between megablocks 40 to 100 m tall: shops at street level, a podium of flats with
homes bolted to the face, towers stepped back above, stacked signs and advertising walls. An expressway runs on piers
above Founders Road, one span broken; enclosed bridges join the blocks higher up. A gutted tower people still live in
(115 m) and one working corporate tower (150 m) close the north-east. West, a viaduct with a market between its piers.
Beyond, block after block into the haze and towers to 280 m.

## The rules it is checked against
`tools/world/megacity.py` holds the layout and fails (exit 1) when one is broken. The numbers are at the top of the file.
- Solid things do not overlap; nothing but wrecks, rubble and barriers stands in a carriageway.
- Every wreck leaves at least 3 m of lane each way.
- Buildings face a street or footway. Fronted things (terminal, bench, billboard) have room in front.
- Street lamps stand on a footway behind the kerb, arm over the road, 18 to 30 m apart; nothing stands on a crossing.
- Wires run pole to pole along one side of a street, spans of 40 m at most, 5.5 m over roads and 4 m over footways, never
  through a building. Every lived-in building has a drop from a pole, from its own side of the road where there is one.
- The expressway's piers stand in the median, clear of junctions and crossings; every bridge lands in a building at both ends.
- Every pool of light has a fixture: the set's lights are generated from the lamps, shopfronts and signs.

The ground (lanes, markings, kerbs, footways) and the wires are built from the same data, so they cannot drift from it.

## Not done
- Nothing is in the game: the game's maps are square tiles with one height, so the expressway, bridges and balconies are
  scenery there, and roads turn only at right angles.
- No people, vehicles that move, rain or interiors; collision is the walk mode's flat grid only.
- Far-off blocks repeat six models; more variants before any of it ships.
