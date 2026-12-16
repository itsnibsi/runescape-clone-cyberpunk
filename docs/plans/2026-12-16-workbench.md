---
status: in-progress
milestone: m4
depends: []
updated: 2026-12-16
---

# A live workbench for content

Status: all seven steps built. The models continue under `2026-12-16-places-from-blueprints.md` step 4.

## Goal
See and judge a model, character, animation or effect before it is in the game, and see each change within a second or
two, with no restart. No server, no save, no area to walk to.

## Steps
1. **The bench.** `client/workbench.tscn` (F6, or a Workbench tab in Jig like the UI gallery): orbit and zoom, pick anything
   in `client/models/`, views for blank grey, game light and game camera, a player beside it for scale, the tile grid and
   footprint drawn. Test: headless smoke that opens every model. Docs: `tech/godot-tools.md`, `tech/system-map.md`.
2. **Live reload.** Watches `.tscn`, `.glb` and the two model builders (GDScript, Blender); a change rebuilds what needs it
   and swaps it in, keeping your camera and view. A broken build keeps the last good one up and shows the error.
   Test: smoke that edits a temporary model and sees it change. Docs: `tech/godot-tools.md`.
3. **Assembled and side by side.** A row or grid of one piece (20 rails), a small set of different pieces that must join,
   and variants next to each other. I can put a set in front of you by name. Test: smoke. Docs: `tech/godot-tools.md`.
4. **Characters and creatures.** NPC looks, worn gear and the dog; silhouette view; play any animation, loop, slow down,
   scrub. Test: smoke that plays each clip once. Docs: `design/characters.md`.
5. **Effects.** Fire one on a button or on a loop, on the player or on a model (departure, ripples, embers to start).
   Test: smoke. Docs: `tech/godot-tools.md`.
6. **The review rule.** `design/content.md` gets the table of what is approved first for each kind of content, and "one
   first, then the rest"; a path rule in `.claude/rules/` loads it with model and content files. Docs only.
7. **First real use, then the how-to.** The rail and one tarped cargo stack, grey first, your notes, then materials.
   **You approve them on the bench.** `design/models.md` is written from what that took. This starts step 4 of
   `2026-12-16-places-from-blueprints.md`; placing them in the town stays in that plan.

## Risks
- Godot normally imports a `.glb` in the editor before it can be shown. Step 2 loads it directly; if materials then differ
  from the game's, the bench reimports instead (a few seconds rather than one). Found out in step 2.
- A bench that lights things differently from the game approves the wrong thing. It uses the game's own environment and
  camera settings, not copies.
- Effects driven by server messages may need splitting from their trigger. If one needs real surgery it goes to backlog.

## Out of scope
Editing or placing things on the bench (it is for looking). Dialogue, quests and skill ladders: still reviewed as text in
chat. UI: stays in the existing gallery. Sound.

## Checking
`studio check --changed` per step, `studio check` at the end. You use it for real in step 7.

## Log
- 2026-12-16 Approved ("Approved, build it in its own worktree").
- 2026-12-16 Steps 1-6 done. Live reload measured: models at once, a Blender script about 4 s (Blender has to start). Grey drafts from `tools/blender/line_kit.py` in `client/models/drafts/line/`. No Jig tab: F6 or one command opens the bench.
- 2026-12-16 Fly camera (WASD, E/Q). Next: the user wants the models done one at a time, starting from their notes on the cargo stack.
- 2026-12-16 Grey crossing on the bench (set `crossing`), deck level with the draft rail heads: in the game the ground under it must rise. Ballast ends skipped by the user, in the backlog.
- 2026-12-16 The user approved the crossing's grey shape ("Keep the shape"). Not yet: materials, placing.
- 2026-12-16 First cargo stack approved: a 4x2 long bay with a crate gone from the top row, faded blue-green tarp. Still in `drafts/`, not placed.
- 2026-12-16 Track shape approved: full size, 4 tiles wide, 8 tiles a piece, raised. Materials and the tidy/overgrown variant still to do. Platform height being picked from `workbench_sets/platform_heights.json`.
- 2026-12-16 Track colour approved ("Perfect"), and `design/models.md` written. Step 7 done.
