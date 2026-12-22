---
paths:
  - "client/scripts/**"
  - "client/ui/**"
---
# Client and interface

Read `docs/design/interface.md` first.

- GDScript is thin presentation glue. Gameplay state comes from server messages; the client sends intents.
- Answer input at once where it is safe to; the server's reply must always be able to correct what was shown.
- The look is `content/ui/base.toml` (`docs/design/ui-format.md`), read by `client/scripts/ui/ui_theme.gd`: change it there. Spacing
  and type come from its scale (`PAD`, `GAP`, `TIGHT`, `FONT`, the `Title`,
  `Note` and `Card` variations). Add to it rather than writing a number in a panel.
- Quiet worn steel: thin frames, dark see-through faces, muted amber only for selected, hovered or edited. No stickers,
  tape or scanlines. Never write a colour in a panel. The concept books are no longer read: what a panel is
  made of is catalogued in `docs/design/ui-elements.md`; use that when building a new kind of panel, with no side-by-side checks.
  Textures come from `client/tools/make_ui_textures.gd`.
- Shared pieces live in `client/scripts/ui/widgets/` (`card`, `action_button`, `meter`, `text`). Use them before writing
  another card, button, bar or coloured label in a panel.
- Panels keep a uniform, landscape default shape: wider rather than taller (the user's wish).
- Every clickable thing has a clear silhouette, hover feedback, a right-click menu and an examine text.
- Check: `studio godot scripts`, then launch the game for the user to judge. No smoke runs or screenshots unless
  chasing a bug.
