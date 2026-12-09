---
paths:
  - "client/**/*.gd"
  - "client/**/*.tscn"
  - "client/**/*.gdshader"
  - "client/project.godot"
---
# Godot client

Read AGENTS.md, docs/engineering/quality-bar.md and the relevant design doc before making non-trivial changes.

- Godot/GDScript is presentation, scene authoring and input glue. Send intents; do not implement authoritative gameplay rules or locally decide inventory, skill, combat or economy outcomes.
- Preserve responsive presentation while allowing server state to correct it. Handle disconnects, stale responses and invalid targets without leaving the UI in a false success state.
- Keep scripts cohesive and typed where useful. Reuse existing theme tokens and UI components instead of introducing one-off spacing, colors or duplicated panel behavior.
- Preserve stable node paths, signal contracts, resource references and script UID files where applicable. Verify scene/resource references after moves or renames.
- client/areas/ scenes are source-authored maps; exported content/maps/ is derived. Regenerate and commit both sides together; never hand-edit exported map data.
- Run the relevant headless smoke test from docs/tech/commands.md. For visual or interaction changes, inspect a screenshot or play in-editor; headless success alone is insufficient.
