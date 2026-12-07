# Interface

The windows over the game. Plans: `docs/plans/2026-12-07-ui-windows.md` and `2026-12-07-ui-look.md`. Chat comes next
(step 9, part 3).

Code: `client/scripts/ui/` (`layout.gd` data, `window_manager.gd`, `ui_window.gd`, `window_strip.gd`,
`settings_screen.gd`, `placeholders.gd`); tests: `client/scripts/ui_smoke.gd` and the window part of `world_smoke.gd`.

## Look
Quiet, worn steel, after the plain panels of RuneScape 3 with our own art: thin raised frames with a few nicks,
scratches and tiny corner screws, a dark slightly see-through face, raised tabs, and muted amber only for what is
selected, hovered or being edited. No stickers, tape or scanlines. Godot's built-in font.

- Colours and the theme: `ui/ui_theme.gd`. Top-level controls set `theme = UiTheme.theme()`; panels pick a variation
  (`MenuPanel`, `ScreenPanel`, or the plain `PanelContainer`).
- Textures: 9-slice PNGs in `client/ui/`, painted by `client/tools/make_ui_textures.gd`
  (`godot --headless --path client -s res://tools/make_ui_textures.gd`, then commit them).

## Playing and editing
- Windows have no title bars and, while playing, no controls. Tabs show whenever windows share a frame.
- `Esc` opens a screen with Resume, Edit interface and Quit game. The game runs on behind it, out of reach. `Esc` first
  closes a context menu, then leaves editing, then opens or closes the screen.
- **Editing:** each window gets a handle (move, or drop on another handle to share a frame), a cross (hide) and a corner
  grip (resize). Drag a tab off its row to pull it out. Reset layout and Done are at the top of the screen.
- A handle sits above its window, or inside its top when the screen edge or another window is in the way. The icon
  strip is drawn above every window, and the Reset layout and Done bar below them, so nothing can bury a handle.
- Moving and resizing snap within 10 px to the screen and other windows; `Alt` places freely.
- Clicks and scrolling on a window never reach the world.

## Windows
| id | default | smallest | notes |
|---|---|---|---|
| `minimap` | top right | 160 x 160 | up to 480 x 480; never tabbed |
| `messages` | bottom left | 240 x 80 | keeps 50 lines, scrolls |
| `inventory` | bottom right | 160 x 220 | 28 empty slots until step 10 |
| `skills` | tabbed with inventory | 160 x 160 | empty |
| `strip` | under inventory | 140 x 40 | one icon per window; never hidden or tabbed |

The minimum game window is 1024 x 640. The default layout is provisional.

**Adding a window:** `windows.add_window(id, title, content, min_size, default_rect)` in `world_view.gd`, and an icon in
the strip. Contents are any `Control`; give it `MOUSE_FILTER_PASS` or `IGNORE` so a camera drag can cross it. Saved
layouts that predate the window get its default place.

## Layout and saving
A layout is a list of frames (tabs, front tab, the nearest screen corner, distance from it, size) and the hidden ids.
A smaller screen pushes windows inside it without changing what is saved. The client sends the layout after each change
and the server keeps it with the character without reading it (ADR 0011). Whatever comes back is repaired or replaced by
defaults, never trusted.
