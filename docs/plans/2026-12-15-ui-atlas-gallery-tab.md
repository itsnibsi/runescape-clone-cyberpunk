---
status: playtest
milestone: m3
depends: [2026-12-14-ui-atlas-v2-widgets.md]
updated: 2026-12-15
---
# Jig 3a, session 1: the UI Atlas gallery as a Jig tab

Status: Steps 1-5 built; click through it in your own editor. Unfinished restart report on branch wip/gallery-restart-report.
(m3-jig item 7). Editor tooling plus a small client change; no protocol, save or server change.

## Goal
The gallery's front end (state list, screen choice, all-at-once, controls) lives in a **UI** tab of the Jig panel. The
stage that draws the real panels stays a game process, so the panels' own scripts run unchanged.

## The one hard fact
Jig tabs run inside the editor, but the panels are not `@tool` scripts: instantiated there they are inert placeholders.
Making ~40 UI scripts `@tool` would run game code in the editor and is the wrong trade. So:

- **The tab is the control surface; the stage is `gallery.tscn` running in Godot's embedded game window.** The tab starts it
  (`EditorInterface.play_custom_scene`) and talks to it over the editor debugger channel (`EditorDebuggerPlugin` on the
  editor side, `EngineDebugger.register_message_capture` on the game side). No file polling, no second window.
- ADR `0024-ui-atlas-stage-process.md` records this and the alternatives (`@tool` panels; a `SubViewport` in the editor).

## Steps (each: tests first where there is logic, then a smoke check and a screenshot)
1. **Gallery model** (`client/addons/jig/gallery_model.gd`, plain GDScript, no scene): the state list as data (name, group,
   place), grouping by panel family (Inventory, Equipment, Skills, Bank, Shop, Make, Dialogue, Chat), search, and the
   message shapes `show_state(name)`, `show_all`, `restart`. Tested headless in `model_test.gd`, like the other tabs.
2. **Stage mode** in `client/scripts/gallery/gallery.gd`: drop its own list and screen picker; keep `_build`, `_framed`,
   `_place`, `show_state`, `show_all`. It answers debugger messages and reports back the state list and which states
   failed to build. F6 on `gallery.tscn` alone still runs and shows state 0 (so CI and the smoke test keep working).
3. **The UI tab** (`client/addons/jig/ui_atlas.gd`, mounted in `plugin.gd` after Quests): grouped state list with search,
   Open stage / Restart, One / All at once, a pass-fail mark per state from the stage's report, and a clickable
   "Open script" for the panel behind a state (existing `opener.gd`).
4. **Gallery controls from the v2 plan** that need the stage: Pause / Step / Speed (`Engine.time_scale`), Reduced Motion,
   and a **contact sheet** export (every state, 1920 x 1080 stage, one PNG under `.godot/jig/`), also as
   `studio godot gallery --sheet <png>` so the user and CI get the same image.
5. **Docs** in the same commit as each step: `docs/design/interface.md` (Gallery), `docs/tech/commands.md`, `docs/plans/m3-jig.md`
   pointer, this plan's checkboxes. Backlog anything that falls outside.

## Decisions to apply
- **1920 x 1080 only** (user's rule until 1.0): the 1280 x 720 and 1024 x 640 stage sizes and the `SCREENS` loop in the
  smoke test go. States keep their smallest-window variants (a window's own minimum, not a screen size).
- States keep living in `states.gd`; adding one is still one line.

## Out of this session (stays in the v2 plan, in order)
Semantic token aliases and the `ItemSlot` / `PrimaryButton` / `DangerButton` variations, the `widgets/` extraction, item
tooltip stat comparison, interface scale 75 to 200 %, and the missing states (XP ring, quest tracker, ability book, level-up
card, combat HUD). The gallery tab is the place those get verified, so it goes first.

## Checking
`studio godot gallery` (every state builds at 1920 x 1080 and all at once), `studio godot plugin` (the tab loads, the model
answers a committed fixture), `studio godot jig` (model tests), `studio check`. A contact sheet looked at by eye before I
call it done; milestone boxes tick only when you are satisfied in play.

## Log
- 2026-12-15 (status before the spring clean): **approved 2026-12-15; steps 1 to 5 built (the contact sheet also as `studio godot gallery --sheet`, checked by eye 2026-12-15); the stage link was run live in a headless editor on a copy of the project (`studio godot ui-live`: 38 states reported and built); not yet clicked through in your own editor.** First slice of [2026-12-14-ui-atlas-v2-widgets.md](2026-12-14-ui-atlas-v2-widgets.md)
