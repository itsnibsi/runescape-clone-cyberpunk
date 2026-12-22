---
status: playtest
milestone: m4
depends: [2026-12-21-editor-suite.md]
updated: 2026-12-22
---
# The map editor, release 1

Status: all 14 steps built 2026-12-22 (`docs/design/map-editor.md`); waits for the user's playtest. Replaces steps 3 to 7 of `2026-12-21-editor-1-spine.md` (edit intents are dropped for save and reload).

## Goal
Lay out a town and a mirrored tower floor inside the running game, never editing a file by hand.

## Steps (one commit each; A, B and C work in parallel after step 1)
1. A: ADR (document, save and reload, no edit intents) and the `MapDocument` binding with every signature, stubbed.
2. A: map writer; round-trip test over every map file.
3. A: document core: uids, place, erase, move, rotate, fields, transactions, undo; property tests.
4. A: ground, height, walls, clips, stamps, mirror, reflect, twins, replace, new squares and regions.
5. A: `var`/`from`/`until` in loader and writer; structured checks with condition-aware overlap; warnings.
6. A: zones keeping comments; save with stale-file refusal, recovery journal and backups.
7. A: `::reload maps` and `World::apply_maps`, zones too (risky: tests first, a review of the diff).
8. B: editor mode, camera, grid, cursor, input lock, against the stub.
9. B: edit view with incremental `apply(delta)`; timing log.
10. B: select, place, wall, ground, height and shape tools; readouts; measure; levels.
11. B: mirror, twins, one-side edit; routes; zones; reference underlay; stage view; play from here.
12. C: palette with search and thumbnails; inspector with conditions; hotbar; grey pieces (content and models).
13. C: stamps; problems panel; save, conflict, recovery, replace and new-region dialogs; unsaved guard.
14. All: swap the stub for the real class; editor smoke in `studio check --godot`; docs.

B and C need only step 1 and the stub, and re-check on the real class as A lands.

## Risks
- `2026-12-22-tower-engine.md` changes `Placement`, `NpcSpawn`, collision and `World` at the same time. Agree who lands
  first; the writer must not compile with an unwritten field.
- `var`/`from`/`until` do nothing in game until tower steps 2 and 3 land; the field names need that owner's yes.
- Applying a reload to a live world has many references to a removed thing (work, fights, talks, timers, rides).
- Validating on the main thread may be too slow on dense squares: measure at step 5.
- GDScript strokes and hill meshes may miss 8 ms: measure at step 9.
- Two plans active is the rule and more already are: the lead parks one.

## Out of scope (to `backlog.md`)
R2 and R3 of the spec; data and UI editors; editing a remote server; the City's district data.

## Checking
`studio check --changed` per step (A), `studio godot scripts` (B), full `studio check` at steps 7 and 14. Then a
playtest: one mirrored tower wing and one market corner, built by the user in the editor.

## Log
- 2026-12-22 spec and plan written; nothing built or run.
- 2026-12-22 level-designer critique taken into R1; builders are now A, B and C.
- 2026-12-22 core and window built on `feat/map-editor-core` and `-ui`, not merged; reload, recovery and polish left (see STATUS).
- 2026-12-22 reload, recovery, polish and the strict smoke done and merged. Two Rust timings miss their budget (see STATUS).
