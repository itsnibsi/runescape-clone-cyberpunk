# Status

Keep this under 60 lines. Overwrite "Last session" each session (`/handoff`); history lives in git.

## Now
- **Milestone 3, Jig** (`plans/m3-jig.md`): items 1-5 done; 6 and 7 built and signed off by you in play (tooltip, scale).
  Slices built of 8 (`::show ui`), 9 (`RB-CONTENT-014`), 10 (`studio bench-route`, `::show spawns`, placement templates),
  11 (`::trace capture` + `studio replay`, `::trace stages`, `::inspect`, `Tab` completion) and 12 (`studio sim`). The widgets
  (`ui/widgets/`: card, action_button, meter, text) are extracted. Each plan's Status line lists what is not built.
- **Next:** your play check of the new tools; then the later slices (Trace Deck: Jig tab, click-to-inspect, spans; Worldsmith:
  height/chunk layers, route client frame; World Doctor: anchors, stairs, `studio world-doctor`; Sim Lab: seeded runs, progression).

## Next fixes (your play feedback, 2026-12-15)
- Gallery: contact sheet PNG has a green tint; Departures label overlaps ("Stop 3 Wwww..." long-name test state); ability book
  should use sub-heading splits between categories, not buttons; level card with unlocks and level-up banner render empty; stage
  stretches its parent container to 1920x1080 so single-element views scroll.
- Gear hover comparison: stacked vertical lines ("+18 Attack", "-2.1kg weight"), coloured by better/worse/same.
- Dev command for faster run speed and instant move-to-target (testing aid).
- Make Jig discoverable: there is no World or Trace tab yet (those slices are unbuilt); map palette is the Godot editor's map dock.

## Waiting for you
- Play check: `::show ui`, `::show spawns`, `::trace capture` then `studio replay repro/<name>.json`, `::trace stages`, `::inspect`, `Tab` after `::`, `studio sim combat npc.feral_dog --attack 10`.
- Map palette dock "Capture template"/"Place template" (editor only, load-tested).
- `decision-log.md`: calls I made while you were away; reverse any you disagree with.
- Godot: restart terminals and the editor so `GODOT` (4.8) is picked up (ADR 0025).
- Signed off: Quest Lab (for now), tooltip, interface scale. Approved: ui-atlas-v2-widgets.
- Still proposed/unconfirmed: none of the plans await approval.

## Open branches
- `bloombench_actionable_plans` is checked out in an Antigravity worktree under `~/.gemini` (local copy only; origin copies deleted).

## Known debt (worth a session each; details in `backlog.md` > Code quality)
- 67 unchecked numeric casts in shared and server (`clippy::cast_possible_truncation`, `cast_sign_loss`): audit
  the item, XP and coordinate ones first.
- 434 untyped GDScript loop variables; then make `untyped_declaration` an error.

## Open questions for the user (lore and naming are the user's call)
- Final game title: still in progress (Rustbloom placeholder, Ashgrid, Lowlight, Afterlight); trademark and Steam check needed.
- Region, place and faction names: decided per region as each is built.
- Decided 2026-12-15: currency "Scrip"; no skill goes past 99; no membership or free-to-play split.

## Last session (2026-12-15)
Spring clean done (`plans/done/2026-12-15-spring-clean.md`). New this session: `studio plans`,
`studio check --changed`, `/plan` `/verify` `/handoff`, workspace lints, cargo-deny, the rust-analyzer LSP plugin
(active from the next session). Restart the terminal and Godot editor so `GODOT` (now 4.8) is picked up.
