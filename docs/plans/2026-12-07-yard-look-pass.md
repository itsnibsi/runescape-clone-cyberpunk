# Yard look pass and asset pipeline (M1 step 7c)

Status: **design, awaiting approval**. The task list is added after approval.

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
