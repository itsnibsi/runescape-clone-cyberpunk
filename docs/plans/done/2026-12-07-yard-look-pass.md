# Yard look pass and asset pipeline (M1 step 7c)

Status: **done 2026-12-07** (style and light accepted by eye).

The town moves to 7d and the minimap to 7e.

## Intent
The yard looks empty, flat and lifeless. Set the game's look on this small area before designing the town, and prove the
route for free third-party art that everything later uses.

## Goals
- The yard reads as a worn rust-belt salvage yard, not coloured boxes on a plane (CLAUDE.md §6 visual direction).
- Every third-party file is logged, and CI fails on one that is not.
- Still 60 fps on mid-range hardware; frame time is measured and recorded.

## Not in this step
The town and its lore, characters and animation, sound, weather and day/night cycle, terrain height, item icons.

## Approaches
- **Free CC0 packs plus our own lighting and ground (chosen):** quick and good looking; packs from different authors can
  clash.
- Make everything ourselves in code or Blender: consistent, but slow and likely to stay crude.
- Lighting and textures only: cheapest, but the yard stays empty.

## Design
**Assets.** CC0 only, from Kenney, Quaternius, ambientCG and Poly Haven. They live in `client/assets/third_party/<source>/`,
because Godot can only load files inside the project (CLAUDE.md §9 shows `assets/` at the root; it gets updated).
`THIRD_PARTY.md` there lists source URL, author, license and changes. A check in CI compares it with the files. Only the
files used are committed, textures at 1K, aiming under 50 MB.

**Ground.** Textured surfaces that blend into each other instead of meeting on a hard edge. Water with slow movement. The
map data does not change.

**Light.** Low overcast sun, softer sky, haze, restrained bloom, and a sodium-orange lamp or two as placed objects.

**Dressing.** Better fence, shed and slag heap, plus catalogue pieces such as barrels, crates, tyres, pallets, rails, a
wrecked vehicle, weeds, bushes and a few trees. Placed with the palette's node types, so you can rearrange them.

**Life.** Swaying vegetation and some drifting dust or smoke.

## Checkpoint
First one texture set, a handful of models and the new lighting, shown to you as before and after screenshots. **You judge
the style there**, before more assets come in.

## Tests
The unlisted-file check (tests first), the existing model bounds and smoke tests, and screenshots. Looks are judged by eye.

## Done when
You press F5 and think it looks like a place.

## Left to the builder
Which packs and pieces, shader details, lamp placement. Examine texts for new named objects are drafts for you to edit;
most clutter is unnamed scenery.

---

# Implementation plan
Executed inline on `main`.

## Review focus
1. A third-party file nobody listed, or a listing with no file: `content-check` fails and names it.
2. Surface edges: blending must not hide where water starts, since water blocks.
3. A texture or model that fails to load: a visible fallback, no crash.
4. Dressing must not change what the smoke tests walk over (3 east, 3 north of the start).
5. Frame time with the new ground, shadows and models.

## Tasks
1. **Asset listing check** in `content-check`: every file under `client/assets/third_party/` is covered by a path in
   backticks in the first column of its `THIRD_PARTY.md` (a folder ends in `/`), and every listed path exists.
2. **Checkpoint:** a few ambientCG ground sets and Poly Haven models, blended ground shader, new light, a few props.
   Before and after screenshots, frame time. **Stop for the style verdict.**
3. After the verdict: the rest of the dressing, water, vegetation, lamps, dust, docs.

## Outcome
- Direction set by the user in three rounds: stylised rather than realistic, then after sundown with lamps as the main light.
- Textures are shrunk and flattened by `client/tools/stylize_textures.gd`; the art is about 2 MB. Trees, grass tufts,
  lamps, fence, shed and scrap heaps are our own simple models.
- Not done, moved to the backlog: drifting dust or smoke, a better scrap heap.
- Frame time on a GTX 1070 (debug build): 11 ms at 1280x720, 16.8 ms at 1920x1080, which is at the 60 fps limit. Lamp
  lights cost about 5 ms of that; trees and tufts are drawn one by one (no batching yet).
- Reviewed by the author only.
