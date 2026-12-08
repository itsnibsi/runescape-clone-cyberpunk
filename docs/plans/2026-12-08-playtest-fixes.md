# Playtest fixes

Status: **built**, all four parts. Of the shadow changes only the two sun splits stayed: grass shadows cost almost
nothing. Login timings are waiting on a run from the editor.

## Goal
Fix what hand testing of the bank, shop, interface and dev readout turned up, and add auto-login and logout.

## Approach
Four parts, each committed and shown with screenshots before the next.

### 1. Small fixes, login and logout
- **Names over heads and items:** the same pixel size at any window height. UI scaling is for later.
- **Bank and shop frame:** panel margin 14 px, slot edges flush with the text, one shared square close button.
- **Bank footer:** "Amount" under the bank grid; one "Deposit all" under the right column, acting on the shown tab.
  A trial: judged from the screenshot. The bank keeps its own copy of the inventory and gear.
- **Shaded side windows:** padlock and "Inventory/Equipment/etc." "Currently unavailable", contents heavily dimmed.
- **Run orb:** bigger number, no `%`.
- **Trees and grass:** each variant's mesh and material built once and shared. Then, measuring draw calls and comparing
  screenshots: grass casting no shadow, and two sun shadow splits instead of four. Each stays only if it saves time
  without looking worse.
- **Auto-login:** a "Log in automatically" box on the login screen, kept in `user://login.cfg`. It applies when the game
  starts. A failed attempt shows the login screen with the error.
- **Login delay:** time each step from clicking Play to being in the world, printed to Godot's Output panel in debug
  builds. Measured from an F5 run, then fix what is slow.
- **Logout:** a button on the `Esc` screen. Saves, stops the local server and returns to the login screen, which does
  not log straight back in.

### 2. Windows
- Resize from any edge or corner, with matching cursors, only while editing.
- Tabs: one text size; icon and label where they fit, else icons with tooltips.
- Remove the icon strip. Windows cannot be hidden until the window system is rethought: the edit-mode cross goes too,
  and a saved layout with hidden windows shows them again.

### 3. Shop
- **Buy** and **Sell** tabs over one grid: the shelf, or the inventory laid out four across as in its own window. The
  panel keeps one size.
- A click selects. A strip below has the name, price, `−` / typed amount / `+` / Max, total, Scrip before and after, and
  the Buy or Sell button. Right-click keeps the quick amounts.
- Things the shop will not buy are dimmed. Their tooltip says so ("Bel won't buy this"), they cannot be selected to
  sell, and no message goes to chat.
- Tooltips: name on one line, Scrip symbol and price on the next.

### 4. Dev view
`F1` cycles off, compact and full.
- **Compact:** FPS, frame time, server tick time, ping. Numbers only.
- **Full:** adds graphs of frame time (with CPU and GPU render time), server tick time and network traffic; draw calls
  (visible and shadow), triangles, video memory; tile and map square, players, NPCs, ground items, nodes; CPU and memory
  of the client and server processes.
- Process figures come from the `sysinfo` crate (version checked when added). GPU load has no portable source, so GPU
  stays in milliseconds.
- Server tick time needs a dev-only message (protocol bump). Ping uses the existing `Ping`.

## Files
- 1: `client/scripts/` (`entity_view`, `ground_items`, `minimap`, `main`, `login_screen`, `world_view`),
  `client/scripts/ui/` (`bank_panel`, `shop_panel`, `veil`, `settings_screen`, `ui_theme`),
  `client/models/` (`low_poly_tree.gd`, `grass_tuft.gd`).
- 2: `client/scripts/ui/` (`ui_window`, `window_manager`, `layout`, `window_strip`).
- 3: `client/scripts/ui/` (`shop_panel`, `hover_tip`, `inventory_panel`).
- 4: new `client/scripts/dev_view.gd`, `shared/src/protocol/`, `server/src/tick`, `server/src/net`, `client-ext/`.
- Docs: `docs/design/interface.md`, `items.md`, `docs/tech/protocol.md`, `versions.md`, `docs/backlog.md`, CLAUDE.md
  §12-13.

## Tests (written first where there is logic)
- UI smoke: title and first slot share a left edge; close button square; resizing from each edge keeps the opposite edge
  still and respects size limits; auto-login choice and skipping it after logout; old saved layouts still load, with every window shown.
- World smoke: logout then login restores the character; shop select, amount limits, total, and dimmed items.
- Rust: tick statistics, the new message's round trip, and that a server without `--dev` never sends it.

## Parked (backlog)
- UI scale setting.
- More prebuilt tree variants, and `MultiMesh` for vegetation.
- Baked lighting. The sun is to move with the day, and the world is assembled at run time from map files, so Godot's
  editor-baked lightmaps fit poorly. Worth another look for fixed lamps if shadows still cost too much.
- Dev console.

## Open questions
None. Starting the server before login waits on the login timings.
