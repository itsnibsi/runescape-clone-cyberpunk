# Making a model

Written from the first two that went through the workbench: the Line's cargo stack and its track
(`tools/blender/line_kit.py`). What is approved when: `content.md` > Review before building. The bench itself:
`../tech/godot-tools.md` > Workbench.

## The loop
1. **One model, grey.** Build it in a `tools/blender/<kit>_kit.py` into `client/models/drafts/<kit>/`.
2. **Look at it before the user does**: front, three-quarter, back and the game camera, with a person beside it. Iterate
   into a temporary folder so the bench only changes when there is something worth seeing.
3. **Put it on the bench** (`workbench_sets/show.txt`) and say what you would question. A choice comes as two or three
   concrete options with a recommendation.
4. **Shape approved: colour**, judged in game light (`1`), which pushes cool colours bluer and wood redder.
5. **Colour approved: commit.** Variants come after that, one at a time, grey again. Placing in the game is last.

## A whole place at once
When a batch is approved together, show it as the place: a set with every model at the position and angle the map files
give it (`workbench_sets/brakemans_cross.json`), over a ground guide built from the map's ground rows. Facing, scale
between neighbours and repeated roofs are obvious there and invisible one model at a time. Give each replacement the
origin and facing of what it replaces, so placing it is a change of model path.

## Placing it
- Move the approved `.glb` out of `drafts/` as it is, and point its kit at the game folder so a rebuild updates that one.
- It takes the grey shape's spot **and its angle**: the blueprint turns things a few degrees on purpose. Place it `loose`
  with `blocks_walk = false`, and keep the blockers that were under the grey shape as that model's own block object
  (`object.line_cargo_block`), or tiles stay blocked with nothing on them.
- Screenshot it from the game camera before and after, same `--at` and `--view`.

## What to check in grey
- **Silhouette from the game camera.** Since 2026-12-24 it is low behind the player: fronts, undersides and tops all show. The stack looked right up close and was a shipping
  container from above until a crate came out of its top row.
- **Proportion against a person and against its job.** The first track was tidy and read as a mine railway; it needed
  full-size rails. When something must fit beside it, stand a dummy of that on the bench (`wagon_guide`).
- **Assembled.** A tiling piece is judged as a long run: a one-tile track visibly repeated every metre. Make the piece
  several tiles long, with its noise periodic over that length so the ends join.
- **Edges and contact.** Ropes bite into cloth and tie off on something; ballast thins into the ground. Straight ramps
  read as kerbs, floating parts read as bugs.
- **What it does to play**: what it blocks, what it hides from the camera, what a character would wade through or clip
  with. These change the model or the town, so raise them before colour.
- **A reason.** The best changes said something had happened: a crate was taken, carts still use the rails.
- **Which layer it is.** Dead, repaired or functioning (`../../world/art-direction.md`): it changes the material, the
  wear and whether it has a light at all. The functioning layer is rare, so most things are dead or repaired.
- **Its tech tell.** A meter, conduit, patch, warning sticker, screen or cable that says what it is and who kept it
  running. Decoration with no tell is clutter.
- **Where the light goes.** One or two small emissive parts with a meaning (cyan working, amber human, red hazard),
  not a glowing box; judge it in game light with the rest of the kit.
- **What it connects to.** Cables and pipes must land on something, in the model or on the map.
- **Readable at the game camera, not just on the bench** (storyboard review, 2026-12-20). Judge it at gameplay
  distance in game light: overhead cables are bundles of at least three strands (about 10 cm across) or they
  vanish; screens show glyphs or cracked dark glass, never a blank white panel; a layer must read by surface
  (dead = broken silhouette, repaired = mismatched parts, functioning = sealed shape with one emissive seam),
  not by caption. Variants of one prop are material/content variants of the approved mesh, judged again in light.

## Building it
- Metres, Z up, facing -Y; the origin is the middle of the south-west tile of the footprint.
- Colour is vertex colour in a `Col` layer, stored linear (`c ** 2.2`), one material per model, as in `town_kit.py`.
- One shade per piece (each crate, sleeper, stone), grime towards the ground on tall things, one or two patches of
  something else where it was repaired.
- Give colour its own `random.Random`, so colouring cannot move an approved shape.
- A kit rebuild rewrites every `.glb` in it, sometimes with different bytes for the same model. Restore the approved
  files you did not mean to touch before committing.
- Check: `studio godot workbench` opens every model and set.
