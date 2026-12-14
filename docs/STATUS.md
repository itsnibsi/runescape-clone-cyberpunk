# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-5 done; 6 (Quest Lab) and 7's first slice (gallery tab) built.
- **Next:** your play sign-off on the two items below, then pick the next M3 plan to approve (item 7 UI Atlas v2
  widgets is the recommended next one).

## Waiting for you
- Quest Lab (`plans/2026-12-14-quest-lab-vertical-slice.md`): try it in play and sign off.
- UI gallery tab (`plans/2026-12-15-ui-atlas-gallery-tab.md`): click it through in your own editor.
- Godot: local is 4.7.2, CI is pinned to 4.8 (`studio doctor` warns). Install 4.8 and point `GODOT` at it; until
  then the editor rewrites `config/features` in `client/project.godot` (ADR 0025).
- Proposed plans waiting for approval: ui-atlas-v2-widgets, ui-inspector-and-visual-regression,
  worldsmith-anchors-and-doctor, worldsmith-editor-and-profiler, simulation-balance-labs, trace-deck-and-repro-bundles.

## Open branches
- `wip/gallery-restart-report`: unfinished gallery "Rebuilt:" status report (5 small client files), parked
  2026-12-15. Merge or drop after the gallery tab sign-off.

## Known debt (worth a session each; details in `backlog.md` > Code quality)
- 67 unchecked numeric casts in shared and server (`clippy::cast_possible_truncation`, `cast_sign_loss`): audit
  the item, XP and coordinate ones first.

## Last session (2026-12-15)
Spring clean (`plans/2026-12-15-spring-clean.md`): docs map, this file, plan frontmatter, archived the Jig
proposal and old notes, split commands, path rules, project skills and hooks, `studio plans` and
`studio check --changed`, workspace lints, CI hardening.
