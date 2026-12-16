---
paths:
  - "client/addons/**"
---
# Editor addons (Jig, map export)

Read `docs/tech/decisions/0023-editor-studio-bridge.md` (Jig) or `docs/design/maps.md` (map export) first.

- Editor code is `@tool`; game scripts are not, and are never made `@tool` to show them in the editor (ADR 0024: run
  them as a game and talk over the debugger channel).
- Keep logic in `*_model.gd` files with no nodes, tested headless by `model_test.gd` (`studio godot jig`); views stay
  thin. Run these, or `studio godot plugin` (plugin shell) and `ui-live` (gallery link), only when chasing a bug.
- Never block the editor: long work goes through `bridge.gd` (a background process), with a visible status.
- Map export output under `content/maps/` must stay byte-stable for unchanged scenes (CI's `--check`).
