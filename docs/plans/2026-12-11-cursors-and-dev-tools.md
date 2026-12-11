# Cursor pictures and the last dev tools

Status: **approved 2026-12-11**; parts 2 and 3 are built, part 1 waits for the pack to be downloaded. Closes the last two Milestone 1 boxes. No protocol, save or content format change.

## Part 1: cursor pictures
- The pointer shows what a left click would do; the tooltip stays as it is.
- Pictures: arrow (walk, nothing, interface), talk (Talk to), attack, take (Pick up, recovery cache), work (Salvage,
  Cook, Fabricate), fish, trade (Trade, Bank, Buy), climb (both ways), look (Read, Watch, Search). While using an item
  on something: the arrow.
- It falls back to the arrow wherever the tooltip hides (menu, `Esc` screen, drag, camera turn).
- Source: Kenney's Cursor Pack (CC0), tinted to our colours, listed in `THIRD_PARTY.md`. Its contents are not yet
  checked: first step is a contact sheet of the picks for approval. Gaps are drawn to match.
- A verb with no picture gets the arrow, and a check fails on any content verb that is not mapped.

## Part 2: `::spawn` and `::tick` (dev server only)
- `::spawn <npc> [count]`: up to 10, on free tiles next to you. They fight and wander like any other, do not come back
  when killed, and are not saved. `::spawn clear` removes them.
- `::tick pause`, `::tick step [n]` (default 1 tick; 6 is a beat), `::tick resume`.
- Pause lives in the tick runner, not the world, so the world stays deterministic. While paused, intents wait in order
  and run on the next step; `::tick` itself is still heard. Leaving the game resumes it.
- Both are listed in the help window, with buttons for pause, step and resume.

## Part 3: overlays (developer builds, client only)
- `::show grid|collision|path|ids|interest`, each toggled on its own, `::show off` for all; also help window buttons.
- Grid: tile edges around you, on your level. Collision: blocked tiles and walls from the client's copy of the map.
- Path: the shared path finder's route from you to the tile under the pointer. NPC routes are not shown.
- IDs: entity id over each player, NPC and ground item.
- Interest: the 15-tile square the server sends, and the 16-tile edge where things are dropped.
- A Settings window (`Esc` > Settings) switches them too, with tick and spawn buttons (asked for on approval).
- Tick timing: the `F1` view already shows average, worst and a graph. Nothing more; per-stage timing stays in the
  backlog.

## Tests and checking
- Server tests first: spawn (placing, limit, no respawn, clear, refused off a dev server) and pause, step, resume.
- Headless check of the verb-to-picture mapping; screenshots of each overlay; `tools/check.ps1`.
- Docs: `interaction.md`, `interface.md`, `commands.md`, `system-map.md`, backlog, roadmap.

## Order
Spawn and tick, then overlays, then cursors (so the picture choice does not hold up the rest).
