---
status: in-progress
milestone: m3
depends: [2026-12-14-ui-atlas-v2-widgets.md]
updated: 2026-12-15
---
# Jig 3b: Runtime UI Inspector and visual regression testing

Status: Approved by me (decision log, bounded autonomy). Slice 1 built: hover inspector (`::show ui`). Not yet: click-to-pin, per-overlay diagnostics, snapshot tests, GdUnit4 spike. Resolution stress profiles are dropped (1080p-only rule).
Goal: make UI layout bugs immediately visible in live play and catch visual/scaling regressions automatically in CI.

## Scope
- **Developer-only Runtime UI Inspector (`::ui inspect` / Jig `UI` tab):**
  - Click any visible Control in a dev client to inspect node path, parent container, position/size/anchors/min-size, resolved Theme + Type Variation, and interaction flags (`hovered`, `focused`, `disabled`, `visible`).
  - Toggleable layout diagnostic overlays: bounding rectangles, anchor/offset pins, container allocations, clipping bounds, minimum-size violations, focus navigation order, overlapping controls, and out-of-parent overflow warnings.
  - Strictly disabled/excluded from release exports.
- **Visual regression & resolution stress tests (`studio test --ui-snapshots`):**
  - Capture deterministic reference screenshots from Gallery v2 (`inventory_empty`, `inventory_full`, `equipment_selected`, `quest_journal_active`, `dialogue_locked_choice`, `bank_many_items`, `chat_long_message`, etc.) via `studio godot shot` under a controlled reference setup.
  - Compare against approved references with configurable pixel/perceptual tolerance and output diff images as CI artifacts on failure.
  - Test both the supported `1920×1080` target and desktop scaling/resolution stress profiles (Jig proposal §6.5) plus long-text overflow cases.
- **GdUnit4 compatibility spike:**
  - Evaluate `GdUnit4` on pinned Godot 4.8 in an isolated check before deciding whether to adopt it for scene interaction tests alongside `studio godot ui`.

## Tests and checking
- Smoke test activating Runtime UI Inspector on live HUD windows and verifying zero errors and clean toggle-off.
- Snapshot comparison test confirming intentional widget change triggers a diff and matching renders pass within tolerance.

## Log
- 2026-12-15: slice 1: `ui_inspector.gd` hover inspector behind `::show ui`; smoke-tested.
