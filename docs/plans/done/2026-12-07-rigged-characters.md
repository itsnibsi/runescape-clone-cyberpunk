# Step 8b: rigged characters

Status: built 2026-12-07, awaiting your try-out.

## Goal
Players and NPCs are animated people who stand, walk and run, replacing the silhouette figures.

## Decided with Nico (from screenshots in the yard)
- Art: Quaternius "Ultimate Modular Men / Women" (CC0).
- **Mara:** the women pack's Worker. **Players:** the men pack's Adventurer (the traveller with a backpack).
- Repaints: your jacket rust orange, other players' moss green, warmer skin so nobody looks cold in the evening light.
- Choosing a body or clothes is left for later (backlog).

## Approaches
- **This pack, built-in animations.** Ready now: idle, walk, run, interact and combat clips on its own skeleton. **Chosen.**
- **Universal base characters plus its animation library.** More animations, but the only free outfits are fantasy.
  Rejected on looks.

Consequence to know about: the shared humanoid skeleton (CLAUDE.md §8) is this pack's 62-bone one. Both builds use it,
so animations and future gear fit both. Art from another source would need retargeting.

## Design
- Only the two models used are added, under `client/assets/third_party/quaternius/`, with their licence and a line each
  in `THIRD_PARTY.md` (about 3 MB each).
- An NPC definition gains `model = "worker"`. `content-check` refuses a model the client does not have. Players use
  `traveller`.
- `client/scripts/character.gd` loads a model, applies the repaint by material name and plays a clip, cross-fading
  between them. `figure.gd` is removed.
- Which clip: `client-ext` already knows each entity's glide, so it reports **standing, walking or running**. A short
  grace period stops a one-frame "standing" between two steps.
- Clip speed is matched to ground speed (1 tile per 600 ms, or per 300 ms) so feet do not skate.
- Click boxes, hover highlight, name tags and turning stay as they are, adjusted for the new 1.86 m height.

## Not in scope
Customisation, equipment on the body, action animations (talking, salvaging, combat), NPCs that wander.

## Tests and checks
- Tests first: the motion state (standing, walking, running, no flicker between steps), the `model` field and its check.
- World smoke: Mara and you have a model, and your clip follows standing, walking and running.
- Screenshots standing and on the move, and frame time compared with today's (~4 ms at 1280x720).
- You judge the feel of the walk and run in the game.

## Open questions
None.

## Outcome
- Frame time 4.2 ms at 1280x720 with three people in view.
- Beyond the plan: the hover highlight was softened (it washed the characters flat yellow), and only the jacket is
  repainted, not the backpack, which shares its materials.
