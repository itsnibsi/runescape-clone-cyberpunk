# The City (the Axis, as built)

The City stands in the game at the east end of the Line (`::tele city`, or the tram). It is the Axis of
[city/axis.md](city/axis.md), arranged by [city/axis-2-buildings.md](city/axis-2-buildings.md) and
[city/axis-3-traffic.md](city/axis-3-traffic.md): 384 x 600 m, textured, with layered sky traffic, a few hover cars on
the streets, signals, monorail, people, shop signs, rain and its own sounds. Zooming in looks up at it. It was built whole on the user's say (2026-12-20), ahead of the milestone; every name
and line is a placeholder for them.

## Rebuild it
```
python tools/world/axis_game.py
blender --background --python tools/blender/axis_kit.py -- client/models/axis
blender --background --python tools/audio/city_jingles.py
godot --headless --path client --import
godot --headless --path client -s res://tools/make_city.gd
godot --headless --path client -s res://addons/map_export/cli.gd
cargo run -p content-check -- --write
```
Change the layout in `tools/world/axis_plan.py` (it checks the plan), never in the generated scene, maps or
`city.toml`. Tiles: x = 896 + east, y = 46 - south (the Line's row is the axis).

## What draws what
`client/scripts/district/district.gd` draws `models/city/district.json`: one kit (`models/axis/city.glb`, a node a building,
so textures are stored once), vehicles and props from `models/city/`, lights, and `district/life.gd` (street routes,
signals, monorail, sky lanes, steam, rain, sounds, each a part of its own). The sky lanes are `sky()` in `axis_game.py`; the flying models
are built by `axis_kit.py`; the upward look is `sky_look` in `camera_rig.gd`. All of it is looks and sound only; the server knows the
collision, the people, the crossings (roads block walking elsewhere), the shops and the station.

## Not done
- Signals do not stop you: you can step onto a zebra on red (drivers brake).
- The monorail cannot be ridden, and its platforms are out of reach. No interiors.
- Sound has no volume setting yet. Sounds are synthesised placeholders.
- Long walking routes are cut into short beats, the server's path search being limited.

## The earlier district
The grid district before this is in git (commit d364147, and `refs/backup/pre-axis` with its last changes). Its kit
(`tools/world/megacity.py`, `tools/blender/megacity_kit.py`) still builds the workbench set, not the game.
