---
status: in-progress
milestone: m4
depends: [2026-12-21-editor-suite.md]
updated: 2026-12-22
---
# The map editor, release 1

Status: spec written 2026-12-22 (`docs/design/map-editor.md`), on the user's "free will" for a top-notch editor. No
code yet. Replaces steps 3 to 7 of `2026-12-21-editor-1-spine.md` (edit intents are dropped for save and reload).

## Goal
Lay out a town and a mirrored tower floor inside the running game, never editing a file by hand.

## Steps (one commit each; A and B work in parallel after step 1)
1. A: ADR (document, save and reload, no edit intents) and the `MapDocument` binding with every signature, stubbed.
2. A: map writer; round-trip test over every map file.
3. A: document core: uids, place, erase, move, rotate, fields, transactions, undo; property tests.
4. A: ground, height, walls, clips, stamps, mirror, new squares; save with stale-file refusal.
5. A: structured checks split out of `load_maps`, editor warnings; `problems()` matches `load_maps`.
6. A: `::reload maps` and `World::apply_maps` (risky: tests first, a review of the diff).
7. B: editor mode, camera, grid, cursor, input lock, against the stub.
8. B: edit view with incremental `apply(delta)`; timing log.
9. B: palette with search and thumbnails; place and ghost; select, move, rotate, inspector.
10. B: walls, ground and height tools; mirror; levels.
11. B: copy, paste, stamps; NPC routes, items, spawn; hotbar.
12. B: problems panel and overlays; save, unsaved guard, play from here.
13. Both: swap the stub for the real class; editor smoke in `studio check --godot`; docs (`maps.md`, `system-map.md`,
    commands).

B's steps 7 to 12 need only step 1 and the stub; 8 onward are re-checked on the real class as A lands.

## Risks
- `2026-12-22-tower-engine.md` changes `Placement`, `NpcSpawn`, collision and `World` at the same time. Agree who lands
  first; the writer must not compile with an unwritten field.
- Applying a reload to a live world has many references to a removed thing (work, fights, talks, timers, rides).
- Validating on the main thread may be too slow on dense squares: measure at step 5.
- GDScript strokes and hill meshes may miss 8 ms: measure at step 8.
- Two plans active is the rule and more already are: the lead parks one.

## Out of scope (to `backlog.md`)
R2 and R3 of the spec; data and UI editors; editing a remote server; the City's district data.

## Checking
`studio check --changed` per step (A), `studio godot scripts` (B), full `studio check` at steps 6 and 13. Then a
playtest: one mirrored tower wing and one market corner, built by the user in the editor.

## Log
- 2026-12-22 spec and plan written; nothing built or run.
