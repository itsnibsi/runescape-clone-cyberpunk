# UI windows (M1 step 9, part 1 of 3)

Status: **approved 2026-12-07, built**; awaiting the verdict in play. Parts 2 (the worn-hardware look) and 3 (chat) get their own plans.

## Intent
Arrange the interface the way you like it, neatly, and find it that way next time.

## Decided with the user
- Windows move freely and resize. Snapping is there but optional.
- No title bars. Playing, windows carry no edit controls at all; handles and the rest appear only while editing.
- Editing is chosen from a settings screen opened with `Esc`.
- Compass and run orb sit **inside** the minimap, so every window has the same frame.
- The default layout is undecided.
- Accepted proposals: `Alt` places freely; tabs; a strip of icons to show and hide windows;
  "Reset layout"; one layout per character, kept on the server; empty inventory and skills panels to try it with.
- A bigger minimap window shows more of the town.

## What you get
```
 Playing                       Editing (from the Esc screen)

 +-------------+                  [⠿ ×]            ⠿ drag to move (or onto another's ⠿ to tab)
 | message     |               +------------+      × hide
 | message     |               | message    |      ◢ drag to resize
 +-------------+               +-----------◢+
```
Windows: minimap, messages, inventory, skills (tabbed with inventory) and the icon strip.

```
 Esc screen              Minimap window           While editing, top of the screen
 +----------------+      +----------------+
 | Resume         |      |(N)        (run)|       [ Reset layout ]  [ Done ]
 | Edit interface |      |       +        |
 | Quit game      |      |                |
 +----------------+      +----------------+
```

## Not in this step
The worn-hardware look, chat input, named layout presets, a UI scale slider (it comes with a settings screen), key
rebinding, real inventory and skills contents.

## Approaches
- **A. Our own window manager over plain Godot controls (chosen):** exactly the chrome we want; we write snapping and
  tabs ourselves.
- B. Godot's built-in sub-windows: moving and resizing come free, but they bring title bars and no snapping or tabs.
- C. Docked split containers: always tidy, but windows cannot be placed freely.

## Builder's calls (correct any of these)
- The `Esc` screen holds Resume, Edit interface and Quit game. The game keeps running behind it, and it blocks clicks
  and camera keys. `Esc` first closes a context menu, then leaves editing, then opens or closes the screen.
- While editing, a small bar at the top of the screen holds Reset layout and Done.
- The edit handle sits at the top centre of a window.
- Windows move only by the handle. Clicks and scrolling on a window never reach the world.
- Snap distance 10 pixels, to screen edges and other windows, when moving and resizing.
- Dragging a tab off its strip (while editing) pulls it out. The minimap and the icon strip cannot be tabbed.
- The icon strip can be moved but not hidden; it holds one icon per window. An icon shows its window, brings its tab forward, or hides it if already in front. Icons are simple drawn shapes.
- The minimap may be any rectangle, 160 to 480 pixels a side.
- Each window remembers its distance from the nearest screen corner. A smaller screen pushes windows inside it without
  changing what is saved; overlaps are left alone. The game window cannot go below 1024 x 640.
- The server stores the layout as text it never reads, at most 8 KiB. Protocol 9, save schema 3.

## Done when
You press F5, switch editing on, move and resize things so they line up, stack inventory and skills, switch editing off,
quit, and find it all where you left it.

---

# Implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans, inline on `main`, task by task.

**Goal:** movable, resizable, lockable, tabbed windows whose layout is saved with the character.
**Architecture:** a pure layout model (`ui/layout.gd`) under a window manager that owns the frames; the server keeps the
serialized layout as an opaque string. **Spec:** the design above.

## Global constraints
- Tests first. Commit after each task. `cargo fmt`, `clippy -D warnings` and `cargo test --workspace` stay clean.
- The protocol is append-only; version 9. A schema 2 save must load.
- GDScript tests use the `x is String and x.is_empty()` pattern, so a script error cannot pass.

## Review focus
1. A saved layout that is broken, from another build, or names unknown windows: defaults fill in, nothing vanishes (task 3).
2. A shrunken screen: every shown window stays reachable, and growing back restores it (task 3).
3. The icon strip can never be hidden or lost, so a hidden window can always come back (tasks 3, 4).
4. Letting go of a drag outside the game window ends the drag (task 4).
5. Hovering or clicking a window does nothing to the world; hidden windows block nothing (task 5).

## Task 1: the server keeps a layout
**Files:** `shared/src/constants.rs`, `shared/src/protocol/{mod,codec}.rs`, `server/src/persist/{snapshot,actor,sqlite}.rs`,
`server/src/world/{mod,player}.rs`, `server/src/net.rs`, `docs/tech/protocol.md`, `docs/design/persistence.md`,
`docs/tech/decisions/0011-opaque-ui-layout.md`.
**Produces:** `MAX_LAYOUT_BYTES: usize = 8192`; `ClientMessage::SetLayout { layout: String }` and
`ServerMessage::Layout { layout: String }`, both appended; `layout: String` on `CharacterSnapshot`, `PlayerProfile`
(empty for guests and new characters) and `Player`.
- [ ] Failing tests:
  - `golden_bytes_layout`: `SetLayout { layout: "ab" }` encodes as `[7, 2, b'a', b'b']`, `Layout` as `[9, 2, b'a', b'b']`.
  - `a_save_from_before_layouts_loads_without_one`: schema 2 JSON gives `layout == ""`; `CURRENT_SCHEMA == 3`.
  - world: `a_layout_is_saved_on_leave` (send, leave, `drain_saves()[0].snapshot.layout` matches);
    `a_saved_layout_is_sent_after_welcome` (and no `Layout` message when it is empty);
    `an_oversize_layout_is_ignored` (8193 bytes leaves the old one).
- [ ] `cargo test --workspace`: fails to compile on the new names.
- [ ] Implement: `SetLayout` is handled in `stage_input` like `SetRun`; migration `add_layout` appended to `MIGRATIONS`.
- [ ] Tests pass; write the ADR and docs; commit `feat: the server keeps an interface layout (protocol 9, schema 3)`.

## Task 2: the client sends and receives it
**Files:** `client-ext/src/session/{mod,entities}.rs`, `client-ext/src/game_connection.rs`, `client/scripts/net_smoke.gd`.
**Produces:** `Session::set_layout(&mut self, layout: &str)`, `ClientEvent::Layout(String)`; Godot
`GameConnection.set_layout(text)` and event `{"type": "layout", "text": String}`.
- [ ] Failing test in the net smoke: set `{"v":1}` before the server restart; after it, that text arrives in a `layout`
  event, else `NET_FAIL:layout`.
- [ ] Implement; net smoke prints `NET_OK` and `PERSIST_OK`; commit.

## Task 3: the layout model
**Files:** create `client/scripts/ui/layout.gd`, `client/scripts/ui_smoke.gd`; modify `client/main.gd`
(`--quit-after-ui-smoke`, prints `UI_OK`), `.github/workflows/ci.yml`.
**Produces** (all static; a *layout* is `{"v": 1, "frames": [frame], "hidden": [id]}`, a *frame* is
`{"tabs": [id], "active": id, "corner": 0..3, "x", "y", "w", "h"}`; corners run top-left, top-right, bottom-left,
bottom-right):
- `anchor(rect: Rect2, screen: Vector2) -> Dictionary` and `place(frame, screen, min_size: Vector2) -> Rect2`
- `snap_move(rect, others: Array, screen) -> Rect2`, `snap_resize(rect, others, screen) -> Rect2`
- `parse(text: String, defaults: Dictionary) -> Dictionary`, `serialize(layout) -> String`
- `join(layout, id, onto_id)`, `pull_out(layout, id, at: Rect2, screen)`, `toggle(layout, id)` (the icon's rule)
- [ ] Failing checks:
  - a 200x100 rect at (1068, 12) on 1280x720 anchors to corner 1; placed on 1920x1080 it is at (1708, 12).
  - placed on 1024x640 then 1280x720 returns the original rect; off-screen results are clamped inside.
  - an edge 9 px from another's snaps flush; 11 px does not; screen edges snap too.
  - `parse` of `""`, `"nonsense"`, `[]` and `{"v":99}` gives the defaults; unknown ids are dropped; a window missing
    from the text gets its default; `strip` is never hidden; non-numbers and sizes below minimum are repaired.
  - `join` then `pull_out` round-trips; `minimap` and `strip` refuse to join; `toggle` shows, raises, then hides.
- [ ] Implement; `UI_OK`; commit.

## Task 4: windows and the manager
**Files:** create `client/scripts/ui/window_manager.gd`, `ui/ui_window.gd`; extend `ui_smoke.gd`.
**Consumes:** `layout.gd`.
**Produces:** `window_manager.gd` (full-screen `Control` that ignores the mouse):
`add_window(id: String, title: String, content: Control, min_size: Vector2, default_rect: Rect2)`,
`apply(text: String)`, `serialize() -> String`, `reset()`, `toggle(id)`, `set_editing(on: bool)`, `editing() -> bool`,
`covers(point: Vector2) -> bool`, `window_rect(id) -> Rect2`, `is_shown(id) -> bool`, `handle_rect(id) -> Rect2`,
`grip_rect(id) -> Rect2`; `signal changed(text: String)` on release of a drag and on show, hide, tab and reset.
- [ ] Failing checks, driven by real mouse events: locked, a drag on the handle's place moves nothing; editing, it moves
  and `changed` fires once; with `Alt` no snap; the grip resizes and stops at the minimum; dropping on another handle
  makes tabs, shown while locked too; a release outside the screen ends the drag; hidden windows do not `cover`;
  `reset` restores the defaults.
- [ ] Implement. Every window gets the same panel. Commit.

## Task 5: the game's windows
**Files:** create `client/scripts/ui/window_strip.gd`, `ui/placeholders.gd`, `ui/settings_screen.gd`; modify `minimap.gd`
(compass and orb inside the map's top corners, sizes to its window, draws as many map squares as are visible), `message_box.gd` (fills its window, scrolls, keeps 50 lines, always shown),
`world_view.gd`, `world_smoke.gd`, `dev_screenshot.gd` (`--edit`), `client/project.godot` or `main.gd` (minimum window
1024x640).
**Consumes:** task 2's calls and task 4's manager. Window ids: `minimap`, `messages`, `inventory` (28 empty slots),
`skills`, `strip`.
**Produces:** `settings_screen.gd` with `open()`, `close()`, signals `edit_requested` and `quit_requested`; the manager
gains the Reset layout and Done bar, shown while editing.
- [ ] Failing checks in the world smoke: all five exist inside 1280x720 with the screen centre uncovered; hover and
  right click over messages do nothing in the world; the strip hides and shows inventory; a changed layout is sent and a
  `layout` event is applied; `Esc` opens the screen, which blocks world clicks; Edit interface starts editing and `Esc`
  or Done ends it; with a context menu open `Esc` only closes the menu; compass and orb lie inside the minimap and
  still work; the minimap resized to 300x240 still walks to the clicked tile.
- [ ] Implement; all smoke tests pass.
- [ ] Screenshots at 1280x720 and 1920x1080, locked and editing; frame time. Update `docs/design/interface.md` (new),
  CLAUDE.md §10, §12 and §13, the roadmap and the backlog. Commit.
