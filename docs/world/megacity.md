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
- `X` **cutaway**: whatever stands between the camera and you sinks to its street level, a whole building or bridge at a
  time, with a lit edge; anything still in the way gets a dithered hole.
- `T` **tilt up close**: zooming in drops the camera towards the street and looks up (by 16 m it is the normal tilt).

At 1080p on the development machine it ran at about 130 to 140 fps in screenshot runs. Neither idea is in the game.

## What stands there
Founders Road crosses Cistern Street between megablocks 40 to 100 m tall, an expressway on piers above Founders Road (one
span broken) and enclosed bridges higher up. Eight kinds of block, none built like another:

| Block | What it is |
|---|---|
| `mega_a` | Brick and ochre tenement: fire stairs, balconies, laundry, water tanks |
| `mega_b` | Capsule stack: round-windowed pods plugged into two cores |
| `mega_c` | Corporate tower that still has money: bronze and black glass, brass fins |
| `mega_d` | Loft block rebuilt with shipping containers and scaffold |
| `mega_e` | Municipal brutalist block: galleries, ribs, a painted block number |
| `mega_f` | Two round white drums over a terraced base, overgrown ledges |
| `mega_g` | A working plant: tanks, chimneys, ducts, catwalks |
| `mega_h` | Market tower with tiled eaves and lanterns |

Each kind also has its own window shape: arches and lancets (tenement), portholes (capsules), hexagons and a triangle
lattice (corporate), trapezoids (brutalist), rounded slots (drums), arched factory lights (works), a jumble (market tower).
Shops have their own boards and interiors, blade signs carry words or a script nobody reads, advertising screens and
painted murals cover the sides. A viaduct with night markets stands west; gutted and corporate towers (115 and 150 m)
close the north-east. Beyond, the same blocks in lighter far copies (`far_*`) and towers to 280 m.

## What moves
The set's `life` entry (made by `megacity.py`) is played by `client/scripts/workbench/life.gd`: right-hand traffic on
Founders Road, Cistern Street and the expressway that keeps its distance, obeys the lights and stops for you; the Line's
monorail over Cistern Street with a station; flyers between the towers; people on the footways who wait at kerbs; rain,
steam, a swimming koi and a turning ring. It is looks only: none of it is game state, and the server knows nothing of it.

The pictures are painted by `tools/blender/megacity_art.py`. **The brand names are placeholders** (Orrery, Tidewell,
Mother Moss, Kestrel, Halcyon, Second Sight, Volt, Hot Broth, Low Tide, Patch Clinic and the rest of `BOARDS`/`BLADES`).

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
  scenery there, and roads turn only at right angles. Traffic and crowds would need a plan of their own.
- No interiors, sound, or vehicles that turn at the junction; people pass through each other and through street furniture.
- Far-off blocks repeat eight models.
