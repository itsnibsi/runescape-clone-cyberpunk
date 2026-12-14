# Bloombench 3a: UI Atlas v2 — widgets, Theme Type Variations, and Gallery

Status: **proposed 2026-12-14, waiting for approval.** Part of [m3-bloombench.md](m3-bloombench.md) (Priority 1 — High). Depends on `2026-12-14-bloombench-plugin-shell.md`.
Goal: evolve the finished UI v1 system (`ui_theme.gd` and existing panels) into **UI v2** built from Godot Theme Type Variations, composable widget primitives, and an expanded Component Gallery (absorbing Phase 1 of postponed `2026-12-14-lab.md`).

## Scope
- **Formalize design tokens & Theme Type Variations (`client/scripts/ui/ui_theme.gd` + `.tres`):**
  - Keep existing v1 colors/fonts/spacing as the truth (`BEZEL_TOP`, `AMBER`, `PAD`, `GAP`, etc.) and expose semantic token aliases (`surface.base`, `surface.raised`, `accent.primary`, `state.locked`, etc.) plus Godot Theme Type Variations (`WindowFrame`, `PrimaryButton`, `DangerButton`, `ItemSlot`, `InsetField`).
  - Updating one frame/token resource updates every window centrally.
- **Composable UI v2 widget library (`client/scripts/ui/widgets/`):**
  - Extract reusable widgets from v1 panels without breaking gameplay: `Window`, `TabGroup`, `ActionButton`, `ItemSlot`, `DialogueChoice`, `ProgressBar`, `ListRow`, and `Tooltip`.
  - Complete the two carry-over items from UI v1 (`done/2026-12-13-interface-restyle-and-windows.md`): **item tooltip stat comparison** against worn gear and **interface scale** (`75–200%`) check across UI canvas + `Label3D` (record findings in an ADR).
- **UI Atlas Gallery v2 (`client/gallery.tscn` + Bloombench `UI` tab):**
  - Extend `states.gd` / `stand_in.gd` to cover all missing v1 states: XP ring & floaters, quest tracker, journal filters, ability book, quest complete billboard, level-up card, combat HUD, and long-text stress states.
  - Fold in `2026-12-14-lab.md` Phase 1 controls: Restart, Pause/Step/Speed (`Engine.time_scale`), Reduced Motion toggle, live parameter sliders, and multi-state contact-sheet export (`studio godot gallery`).

## Tests and checking
- `studio godot gallery` smoke test instantiates every widget & panel state with zero script errors.
- `studio godot ui` layout save/restore smoke test passes; visual inspection of generated gallery contact sheets.
