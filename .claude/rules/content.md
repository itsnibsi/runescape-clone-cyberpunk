---
paths:
  - "content/**"
  - "tools/content-check/**"
---
# Content

Read `docs/design/content.md` first (scripts: `docs/design/scripting.md`).

- Refer to things by stable string key (`item.scrap_steel`). Numeric ids live in `content/ids.lock`.
- After adding content: `cargo run -p content-check -- --write`. Rename or remove with `--rename` or `--retire`, never
  by hand. Run `content-check` before saying it works.
- Data is TOML; scripts are only for behaviour data cannot express.
- `content/maps/` is generated from `client/areas/`; don't hand-edit it.
- Writing: short lines, a distinct voice per NPC, the region's tone, no exposition dumps, dry character-driven humour.
  Tone and lore are the user's call (`docs/world/world.md`).
- No RuneScape text, names or lore.
