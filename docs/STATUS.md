# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-5 done; 6 (Quest Lab) and 7 (tooltip comparison, interface scale, gallery) built.
  Slice 1 of items 8 (`::show ui` inspector), 9 (reachability check `RB-CONTENT-014`) and 12 (`studio sim combat|loot`)
  built by me under the bounded-autonomy rule (decision log). Item boxes stay unticked until you have tried them.
- **Next:** your play sign-off. Then, in my order: item 11 (Trace Deck: needs a design for replay bundles), 10
  (Worldsmith editor: needs your editor), and the later slices of 8, 9 and 12 (listed in each plan's Status line).

## Waiting for you
- Try in play: hover gear in the bag (stat comparison); Settings > Display > Interface scale; `::show ui` (UI inspector); `studio sim combat npc.feral_dog --attack 10`.
- Quest Lab (`plans/2026-12-14-quest-lab-vertical-slice.md`): try it in play and sign off.
- UI gallery tab (`plans/2026-12-15-ui-atlas-gallery-tab.md`) and its new states (`plans/2026-12-15-ui-atlas-missing-states.md`,
  29 more states for 11 panel families): click them through in your own editor.
- `decision-log.md`: calls I made while you were away, each with 3 options; reverse any you disagree with.
- Godot: `GODOT` now names the 4.8 console (`D:\Tools\Godot-4.8`; the old value is in `GODOT_PREVIOUS`). Restart
  terminals and the editor so they pick it up (ADR 0025).
- Proposed plans waiting for approval: ui-atlas-v2-widgets, ui-inspector-and-visual-regression,
  worldsmith-anchors-and-doctor, worldsmith-editor-and-profiler, simulation-balance-labs, trace-deck-and-repro-bundles.

## Open branches
- `bloombench_actionable_plans` (merged) is checked out in an Antigravity worktree under `~/.gemini`. Stale on origin: `chore/engineering-governance` (reverted PR #1), `bloombench_actionable_plans`
  (merged): delete when convenient (`git push origin --delete <name>`).

## Known debt (worth a session each; details in `backlog.md` > Code quality)
- 67 unchecked numeric casts in shared and server (`clippy::cast_possible_truncation`, `cast_sign_loss`): audit
  the item, XP and coordinate ones first.
- 434 untyped GDScript loop variables; then make `untyped_declaration` an error.

## Open questions for the user (lore and naming are the user's call)
- Final game title: **Rustbloom** (placeholder), **Ashgrid**, **Lowlight**, **Afterlight**; trademark and Steam name check needed.
- Region, place and faction names: decided per region as each is built (frame settled: `world/world-plan.md`).
- Currency name ("Scrip" is a placeholder).
- Whether some skills should go above level 99.
- Membership/free-to-play split: probably none (no MTX); confirm.

## Last session (2026-12-15)
Spring clean done (`plans/done/2026-12-15-spring-clean.md`). New this session: `studio plans`,
`studio check --changed`, `/plan` `/verify` `/handoff`, workspace lints, cargo-deny, the rust-analyzer LSP plugin
(active from the next session). Restart the terminal and Godot editor so `GODOT` (now 4.8) is picked up.
