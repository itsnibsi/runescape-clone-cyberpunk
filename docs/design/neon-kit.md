# The neon kit: how the new models are made

Every model of the 2026-12-22 rework is built by a script in `tools/blender/neon/` from the pieces in `nk.py` (its
docstrings are the reference), so the whole world shares one hand. What a model should say is in
`../world/art-direction.md`; this file is how to make one.

    blender -b --python tools/blender/neon/<kit>.py -- [name ...]    # writes client/models/neon/<kit>/<name>.glb

`studio art neon [kit ...]` does the same for you, and redraws the signs first if their script changed.

## What it is made of
Five shared materials, swapped in by name at import (`client/scripts/neon_materials.gd`), so a street batches:

| Material | Call | What it is |
|---|---|---|
| `nk_main` | `box`, `cyl`, `rod`, `lathe`, `prism`, `ball`, `pipe`, `cable`, `quad` | everything solid. Colour is in the vertices; what it is made of (`SURFACES`) is in the UV. Brick, corrugation, panels, tiles, planks, rust, streaks and rain are drawn by the shader, in the model's own metres |
| `nk_main` lights | a light name instead of a surface: `"glow:cyan*3"`, `"flicker:amber"`, `"pulse:red"`, `"screen:green"` | small lit parts. The number is strength, 1 to 7 |
| `nk_window` | `window(...)` | glass with rooms behind it, some lit, some with somebody in them. Never model a lit window as a yellow box |
| `nk_sign` | `sign(name, ...)` | a cell of the atlas (`client/models/neon/materials/signs.json`): signs, blades, posters, boards, screens, running lines. `power=0` is paint (posters, stickers, graffiti) |
| `nk_holo` | `sign(name, ..., holo=True)` | light hanging in the air |
| `nk_glow` | `halo`, `pool`, `beam` | the soft edge of a light: round it, on the ground under it, in the haze |

A real light is `m.light(...)`, and then the model to place is the `.tscn` written beside the `.glb`.

## Rules
- Metres, Z up, front facing -Y. Origin: the middle of the **south-west tile** of the footprint, so a 3 x 2 thing spans
  x -0.5..2.5 and y -0.5..1.5. A person is 1.86 m, a door 2.3 m, a storey 3.2 m.
- **Silhouette first.** The camera hangs 8 m behind the player and looks down at about 17 degrees, and can go to 32 m and 80 degrees: fronts first, then roofs and tops.
- **Tell a story with it**: who fixed it, with what, and where its power comes from. Three materials on one repaired thing.
- **Budget**: a prop 200 to 1500 triangles, a hero prop 3000, a building 2000 to 9000, a landmark 25000. Do not model
  what the shader draws (bricks, corrugation, rivets, planks).
- **Light**: at most one real light on a prop and two on a building; use `pool`, `halo` and `beam` for the rest. A thing
  that shines has a housing. One accent colour a prop, two a building. A pool's power is 0.1 to 0.3, a halo's 0.1 to 0.5.
- **Colour**: most of a model is concrete, steel, rust and faded paint. Bright paint is a panel, not the whole thing.
- Three layers (dead, repaired, functioning) read by surface: broken and dark, mismatched, sealed and clean.
- No RuneScape, no real brands, no real scripts: signs come from the atlas.

## Looking at one
A set in `client/workbench_sets/<file>.json` (`{"look": "night", "lights": [], "view": [east, south, yaw, pitch, distance],
"items": [{"model": "neon/street/vending.glb", "at": [0, 0]}]}`), then

    $GODOT --path client --resolution 1600x900 res://workbench.tscn -- --set=<file>.json --shot=<absolute.png>

The workbench reads the `.glb` straight from disk, so nothing needs importing first.

## Items
`items.py` builds every item (`neon/items/<name>.glb`, the key without `item.`) and what players wear or hold
(`worn_<name>.glb` with the `.tscn` that names its bone). Other rules than for props: 60 to 600 triangles (worn vests a
little over), up to about 1.6 times life size, lying as dropped, and told apart by outline and colour. Cooked fish is the
raw fish's shape, browned, on something (a skewer, a pan, a bowl). After a change, redraw the icons
(`client/tools/render_item_icons.gd`) and look at them side by side.

## Water spots
A spot is a scene in `client/models/spots/` named for the npc: a flat card drawn by `scripts/spot_water.gdshader` (stirred
water, rings, bubbles, shadows of what lives there, running water, light from below), now and then a fish clear of it
(`spot_fish.gdshader`) or steam (`spot_steam.gdshader`), and one model of what stands at the edge (`spots.py` to
`neon/spots/`). Shaders move it all, so there are no scripts and no lights, and the root keeps `metadata/still`, which
fixes the clickable size whatever the model. What tells two apart: the water's colour, what swims (size, shape, number,
bend) and the gear.

## The City
`city.py` builds the capital's monuments, street pieces and shop fronts (`city_*`, defined in
`content/data/objects/city_kit.toml`). A front is 2 deep, street face south until turned. `city_leg_1x1` / `city_leg_3x3`
are unseen blockers for under arches, the overhead line and the tram shed.
The old building shells (`client/models/axis/city.glb`) are dressed by `tools/art/city_facades.py`: it repaints their
walls and hangs boxes on the walls people can reach, with the file's own materials so the district cut-away still works
(the nk shaders cannot be cut away). Safe to run again.
