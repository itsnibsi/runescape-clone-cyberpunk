---
status: done
milestone: m3
depends: []
updated: 2026-12-15
---
# Developer tools overhaul: the arena, bookmarks, commands, flags, cropped screenshots

Status: Done (2026-12-15): crop flags, the arena, bookmarks, `::hit`/`::hurt`/`::heal`/`::effect`/`::clear`/`::help`, and the `--wait`/`--cam`/`--seed`/`--no-ui`/`--only` flags with `studio godot arena`. `::xp` exists; `::quest` is `::var`; `::cam`, `::time` and `::kit` are in the backlog. The release exclusion waits for a release pipeline (backlog).
cost a login, a world build and a full 1080p screenshot each time, and the surroundings add noise. Everything here is
developer-only (a dev server, a debug client); nothing reaches a release build or a player's save. Nothing is final.
Builds on `done/2026-12-11-cursors-and-dev-tools.md` (`::spawn`, `::tick`, overlays) and `docs/tech/godot-tools.md`.

## Goals
- Look at the thing being worked on in seconds, on a small cropped picture, with no world around it.
- Set up the situation by command, not by hand or by prespawned stand-ins: only what a task needs exists.
- The arena runs the real server, ticks, models and client, so what is seen there is what players will see.
- Every feature plan lists the dev commands it needs; the help list is built from one table, so it never lags.

## 1. Cropped screenshots (first, smallest)
Flags on the existing `--screenshot=` run (`client/scripts/dev_screenshot.gd`), saved as before at an absolute path:
- `--crop=x,y,w,h`: save only that rectangle of the frame (screen pixels).
- `--around=<what>`: crop to a box around something: `self`, `npc/<key>` (the nearest one), `ui/<window>` (a window by its
  manager name), or `x,y` (a tile). `--pad=<px>` margin (default 80), `--min=<w>x<h>` smallest crop (default 320 x 240).
- `--window=WxH`: run the window at that size (default 1920 x 1080, the new default), for the gallery-style size checks.
- Output also prints the crop size, so a too-big picture is noticed. Full frames stay the default for looks that need them.

## 2. The arena
- **A real map square**, hand-built like the others (an area scene and an entry in the exporter), flat, one colour of
  plain ground with a grid-like tint so scale reads, a sky, even light, no props, no NPCs, no objects, no spawns.
  It sits **on the ground, far from every region** at a square nothing links to (suggested: well outside the planned
  world, in the unused south-west, so the 3 x 3 streaming around it loads only empty neighbours). Final square:
  **settle when building** after checking `world-plan.md` and the exporter's bounds.
- `::tele arena` and `--at=arena` (the screenshot and play flags) go there; no path leads there and it is on no map,
  minimap marker or board.
- **Dev builds only:** the square is left out of release exports (a flag in the exporter and `content-check`), and
  `::tele arena` is refused on a non-dev server like every command.
- It holds nothing until told: `::spawn <npc> [n]` (exists), `::item`, `::setlevel`, and the new commands below.
- A smoke test teleports there, spawns a dog, checks the tick and the square's emptiness (no objects, no NPCs).

## 3. Saved teleport locations (bookmarks)
- `::mark <name>` saves where you stand; `::marks` lists them; `::unmark <name>`; `::tele <name>` takes built-in
  places (`PLACES`, now also `arena`) and marks alike (a mark wins a clash; the built-in is still `::tele place:<name>`).
- **Stored in a dev file, not the save:** `dev/marks.toml` next to the server's database (git-ignored), read at start,
  rewritten on change. No save-format change and no migration; a dev server only. Names: lowercase, 1 to 24 characters.
- Level and tile are kept. Marks on tiles that stop being walkable are refused politely at use ("You cannot stand there").

## 4. More commands
Each is dev-server-only, audited like `::item` where it moves items, and listed in `::help` and `F2`. Kept small and
named for what a task needs; more arrive with the feature that wants them (see the last section).
- **Combat and feedback** (wanted now): `::hit <kind> [n]` makes a harmless splat of that kind on your target or you
  (no damage); `::hurt <n>` and `::heal <n|full>` set your health; `::effect <word> [seconds]` puts an effect on you or
  your target; `::clear` removes what `::spawn` made.
- **XP and levels** (for the XP ring): `::xp <skill> <amount>` grants XP the real way (events and level-ups included);
  `::setlevel` stays.
- **Quests** (for the tracker): `::quest <key> <state>` moves a quest to new, active or done, and `::quests` lists them.
- **Look at things:** `::cam yaw|pitch|zoom <n>` sets the camera (also as flags below), `::time <hour>` the light.
- **Kits:** `::kit <name>` a named bundle (items, levels) from `dev/kits.toml`, so a test starts from a known state.
- `::help [word]` is generated from one command table (name, usage, one line, owner), and a test fails if a command is
  missing from it or from `godot-tools.md`.

## 5. More flags
On the client's dev runs (`dev_screenshot.gd` and play from the editor), all optional:
- `--cmd="::spawn feral_dog;::hit guarded 7"`: chat commands sent in order once in the world, before the shot.
- `--wait=<seconds>` how long to settle before the shot (default as now); `--at=<place|mark|x,y>` now also takes names.
- `--cam=yaw,pitch,zoom`: where the camera stands. `--seed=<n>`: world RNG seed, so a shot repeats exactly.
- `--no-ui` / `--only=<window,...>`: hide the interface or show only some windows, for clean pictures of the world or a panel.
- `studio godot arena [commands]` is shorthand for a cropped shot in the arena; `studio godot shot ...` passes
  every new flag through. Documented in `godot-tools.md` with one example of each.

## 6. The command idea
Read as: **each feature plan gets a "Dev tools" line naming the commands and flags it needs**, built in the same step as
the feature, so the checking loop never waits for tooling. (If you meant something else, such as a `::idea <text>`
command that appends a line to `docs/backlog.md`, say so; it is small and can join step 4.)

## Order
1. Crop flags (`--crop`, `--around`, `--window`). Check: a cropped shot of the enemy strip.
2. The arena square, `::tele arena`, `--at=arena`, the release exclusion, smoke test.
3. `::hit`, `::hurt`, `::heal`, `::effect`, `::clear`, and the help table; bookmarks.
4. `--cmd`, `--wait`, `--cam`, `--seed`, `--no-ui` / `--only`, `studio godot arena`.
5. `::xp` and `::quest` arrive with the XP ring and the quest tracker (parts 2 and 3 of
   `2026-12-14-combat-xp-quest-interface.md`), which are then checked in the arena.

## Tests and checking
Server tests first for commands (accepted on a dev server, refused elsewhere, bad arguments, limits) and bookmarks (save,
reload, clash, unwalkable tile). `content-check` and the exporter check the arena is excluded from release. A world
smoke teleports to the arena and back. `studio check`. Docs: `godot-tools.md`, `system-map.md`, this plan moved to
`done/` when finished.

## Risks and open questions
- **Where the square goes** and that the exporter and streaming accept a lone far square (check bounds first).
- `::hit` needs a server event with no damage behind it; keep it clearly marked dev-only so it can never be sent by a
  normal path (a test checks that).
- Scope: step 1 and 2 stand alone and can be approved and built first, then 3 to 5 as the features ask.

## Log
- 2026-12-15 (status before the spring clean): **approved 2026-12-14. Steps 1 (crop flags) and 2 (the arena, square 0,8, `::tele arena`, `--at=arena`, `--cmd`) built; release exclusion waits for a release pipeline; steps 3 to 5 not started.** Asked for by the user while building the enemy strip: visual checks
