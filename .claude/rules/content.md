---
paths:
  - "content/**"
  - "tools/content-check/**"
---
# Content

Read `docs/design/content.md` first (scripts: `docs/design/scripting.md`).

- Refer to things by stable string key (`item.scrap_steel`). Numeric ids live in `content/ids.lock`.
- After adding content: `cargo run -p content-check -- --write`. Rename or remove with `--rename` or `--retire`, never
  by hand. Run `content-check` before committing.
- Data is TOML; scripts are only for behaviour data cannot express.
- `content/maps/*.toml` is the source of the world (the Godot area scenes were retired 2026-12-21). Until the in-game editor lands, edit by hand only small things and run `content-check`.
- Writing: short lines, a distinct voice per NPC, the region's tone, no exposition dumps, dry character-driven humour.
  Tone and lore are the user's call (`docs/world/world.md`).
- No RuneScape text, names or lore.
