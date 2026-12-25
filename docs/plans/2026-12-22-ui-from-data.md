---
status: in-progress
milestone: m3
depends: [2026-12-21-editor-suite.md]
updated: 2026-12-25
---

# The interface as data: one format, themes, a widget kit, an editor

Status: steps 1–7 done; step 8's named windows done (through Messages, plus trade, exchange and combat since). Remainder: the hand-written windows the named set never covered (make, dialogue, departures, options, help, login) — audit 2026-12-25 below.

## Goal
A window is a file that any client could draw. Looks change by editing data, live. An editor makes and changes windows.

## Shape
- `content/ui/*.toml` holds windows (a tree of widgets) and themes (colours, spacing, type, frames). No Godot words.
- `shared::ui` reads and checks it, so another client gets the same rules for free. `content-check` runs it.
- A widget names the data it shows (`bank.slots`) and the intent it sends (`withdraw`). No logic in the files
  (ADR 0032: no client scripting). Both sets of names are closed and checked.
- The Godot client is the first renderer. Where a player puts their windows stays as it is (`ui/layout.gd`).

## Steps
1. Format and checks: `docs/design/ui-format.md`, an ADR, `shared::ui`. Tests: each widget parses; bad names refused.
2. Theme as data: the tokens in `ui_theme.gd` move to a theme file. Check: screenshots before and after match.
3. Widget kit: only what the bank and inventory need (`ui-format.md`); others arrive with the window that wants them.
   A gallery shows every one. Check: gallery smoke.
4. The bank window from a file. Check: the UI and world smokes' bank checks pass unchanged.
5. The inventory window the same way.
6. Live reload of windows and themes, and a second theme to prove a look is only data.
7. Interface editor: widget tree, palette, properties, preview at three window sizes, save. Comments in the file
   survive a save. Tests: load, save, load gives the same window.
8. The other windows, one commit each. Maps and the minimap stay hand-drawn widgets the format can place.

Docs with each step: `ui-format.md`, `interface.md`, `system-map.md`. Steps 5 and 8 can run in parallel sessions.

## Choices (recommended first)
- **Who places the widgets:** (a) the format has a few layout rules (row, column, grid, fill, fixed) with written
  meanings, and each client applies them with its own tools; (b) `shared` computes every rectangle and clients only
  paint: identical everywhere, more to build, and text has to be measured in each client anyway.
- **When the editor arrives:** (a) after two real windows (as above), so it edits a proven format; (b) after step 3.

## Risks
- The format grows into a second engine. Cap: layout, looks, data names, intents. Nothing else.
- A ported window loses a small behaviour (drag, hover, keys). The UI smoke stays unchanged as the guard.
- Three plans are already in progress (rework, cut 6, client performance); park client performance to start this.

## Out of scope
A second renderer, a restyle, scripting in the interface, text over heads and other things in the world.

## Checking
`studio check`, `studio godot ui` and screenshots at each step; the user judges the editor and the looks in play.

## Log
- 2026-12-22: spec done; parked behind the map editor before step 1.
- 2026-12-22: step 1 done. `shared::ui`, the schema and the checks, with today's look, the bank and the inventory as real files in
  `content/ui`. Writing them showed a gap: widgets with parts of their own look. A part is now its own style.
- 2026-12-22: step 2 done. The client's whole look comes from `base.toml`, the hand-drawn frames, tabs, slots and menus too, not
  only the constants. Checked by listing every item of the Godot theme and by pictures before and after. Meant changes: a button held under
  the pointer looks pressed (it fell back to the engine's own box), and the gear slots' edge lies inside the slot. Next: step 3.
- 2026-12-22: step 3 done. `built_window.gd` makes a window from its file, with every widget of the format. The bank and the inventory from
  their files stand in the gallery beside today's and look the same. The worn gear's grid, the search box and the tabs became widgets
  of their own, and the hand-written bank and equipment windows use the first two. Next: step 4.
- 2026-12-22: step 4 done. The game's bank is made from `content/ui/bank.toml`. Its menus, amounts and messages come from
  `shared::ui` (`menu.rs`); the seven bank functions of `GameConnection` became one `send_intent`. The world smoke's bank checks pass
  unchanged, and the pictures match. Meant change: banked food no longer offers "Eat", which never worked. Next: step 5.
- 2026-12-23: step 5 done. The inventory comes from `content/ui/inventory.toml`: its slots, menu, title, sizes and first place. Use, the
  shade and the sums in its tooltip stay in `world_view.gd`.
- 2026-12-23: step 6 done. A saved file is on screen within about a second, with what the player had set kept; a broken one changes nothing
  and says why. The second look (`gallery/second_theme.gd`) reaches every window. What it does not reach is written in code, to move into
  the theme with each window in step 8: the journal's three quest colours, the scrip mark, the ability plates, and the black and
  white washes of the ability bar, meters, implants and experience drops. Next: step 7, the interface editor.
- 2026-12-23: step 7 done (`2026-12-23-ui-editor.md`, `design/ui-editor.md`). Next: step 8, the other windows.
- 2026-12-23: step 8, the shop. It comes from `content/ui/shop.toml`, which brought `separator`, `price`, `quantity` and labels the game fills in.
  The world and UI smokes' shop checks pass unchanged, and its six gallery states match to the pixel. The scrip mark's colour is in the theme now.
- 2026-12-23: step 8, the equipment. `content/ui/equipment.toml` brought `scroll`, `<style>_filled` and the implants' data names; the implants'
  colours are in the theme. The Gear tab matches to the pixel. Meant change: the edge of an implant slot lies inside the slot, as the gear's
  does since step 2.
- 2026-12-23: step 8, the skills. `content/ui/skills.toml` brought `list` (rows the game makes), `picture`, `tip` and labels that are `whole`. The
  colours of a skill's bar and the empty part of every bar are in the theme. The pictures match but for one shade in 255 of the bars.
- 2026-12-23: step 8, the character. `content/ui/character.toml` brought `line` (words and what the game says of them) and `choice`. The
  words, the order and the tips are all in the file now.
- 2026-12-23: step 8, the journal. `content/ui/journal.toml` brought `dropdown` and `cycle`; the three quest colours are in the theme, for the
  quest book and the tracker too. Meant change: as in the bank, Enter or a click elsewhere leaves the search box.
- 2026-12-23: step 8, the abilities. `content/ui/abilities.toml` is one list in a scroll. In the theme now: the ability plates and pips, the
  washes of the ability bar, and the experience rings.
- 2026-12-23: step 8, the messages, the last of the windows it named. `content/ui/messages.toml`; the lines themselves live on when the window
  is made again, and `send` is the button's `do`.
- 2026-12-25: audit. From data now: bank, inventory, shop, equipment, skills, character, journal, messages, trade, exchange, combat. Still hand-written (not in the named set): make, dialogue, departures, options/settings, help, login, board, goals/tracker pieces, ribbon, world map and minimap (hand-drawn by design). Step 8 remainder is choosing which of those move, one at a time; the make window rework already waits in `backlog.md`.
