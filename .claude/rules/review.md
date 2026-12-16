---
paths:
  - "client/models/**"
  - "client/workbench_sets/**"
  - "tools/blender/**"
  - "client/tools/make_world_models.gd"
  - "content/**"
  - "docs/world/**"
---
# Show it before building it

Read `docs/design/content.md` > Review before building. New content is shown to the user in its cheapest form that could
still be wrong (grey model on the workbench, quest beats or text in chat, a ladder as a table) and waits for their answer
before the expensive work. One piece of a batch first, then the rest.
