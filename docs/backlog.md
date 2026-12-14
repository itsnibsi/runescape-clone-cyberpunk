# Backlog (out of scope for Milestone 1)
- The Exchange, multiplayer, crews, Construction, Netrunning, other regions.
- Pathfinding performance beyond the slice: worst-case search is ~0.8 ms (see `docs/design/pathfinding.md`). Revisit
  with a smaller window for short targets, early exit or jump-point search before tens of concurrent players.
- Entities larger than 1x1, entity blocking, doors and other dynamic collision, projectile line of sight.
- `godot --headless --import` segfaulted (exit 139) on Windows with Godot 4.7.2 earlier; it exited 0 during step 4, so
  it may be intermittent. CI still tolerates a non-zero exit. Investigate only if it gets in the way.
- Network hardening: connection cap and per-IP limits, rate limiting beyond the 4-intents-per-tick cap.
- Tick input record/replay file for deterministic replay of a whole session.
- Interest management with a chunk grid (8x8) instead of the O(players^2) scan, once player counts grow.
- Real character kit, terrain and props for the client (placeholder shapes for now); arrives with
  the first real area (M1 step 7c) and the asset pipeline.
- Menus on other players; tighter click shapes than a box per model; doors (options on wall pieces).
- Client reconnect after a dropped connection; connecting to a remote server (the node already has `connect_to`).
- Camera zoom/orbit speed settings and rebindable keys (`docs/design/interaction.md`).
- Minimap: ground textures mixed into the drawn map, icons for banks and shops once they exist, a world map.
- Per-stage tick timing inside the world (the runner currently times drain, world and route only).
- Visibility messages could batch with `Sync` once interest filtering is chunk-based.
- Passwords and the online account service (the `password_hash` column is reserved), several characters per account, a character
  creation screen, name changes, account deletion.
- Client retry on `AlreadyLoggedIn` right after a logout (the server releases the name one tick later); today the login screen
  just shows the message.
- Immediate saves for economically important events once trades and the Exchange exist (`docs/design/persistence.md`).
- Rethink the window system, including hiding and bringing back windows.
- A dev console.
- More on the Settings window (the user's wish for "a comprehensive settings screen for all kinds of stuff"). It has
  Display (the developer figures) and Developer pages. Candidates: window mode, vsync and frame cap, shadow quality,
  interface scale, camera zoom and turn speed, colour-blind palettes, chat options, sound. (Key rebinding, reduced motion and flicker are built.)
- A UI scale setting that sizes panels and the words over the world together.
- More tree variants (each is built once and shared), and `MultiMesh` for vegetation.
- Baked lighting for fixed lamps, if shadows cost too much. The sun is to move and the world is assembled at run time, so
  editor-baked lightmaps fit poorly.
- Maps: downloading squares from a server, draw batching (MultiMesh), piece thumbnails in the palette, an editor outside
  Godot.
- Rendering performance: 1080p is at the 60 fps limit on a GTX 1070. Batch repeated models (trees, tufts, fence), cull
  distant lamp lights, and measure a release build before the town is built.
- Look: drifting dust or smoke, a scrap heap that reads as scrap, a sky with clouds, real character models.
- Character customisation: choosing a body, clothes and colours at creation and later.
- Action animations (talk, salvage, combat) using the clips the character pack already has.
- Height: upper planes (stairs, ladders, roofs that hide, bridges) and terrain height (hills; mostly visual, but picking,
  placement and the map format follow the ground). Take up right after the slice, before more areas are built.
- Ambient chatter (unprompted remarks and two-NPC exchanges): built and removed on the user's call, as likely to get
  repetitive. Commit `ed800e5` has it, with drafted exchanges, if a rarer or event-driven form is ever wanted.
- Chat: private, crew and trade channels, filter tabs, friends and ignore lists, history across logins, word filtering.
- More character builds from the Quaternius packs: today everyone is one of two bodies, repainted.

- Interface: named layout presets, a UI scale slider and key rebinding (they want a fuller settings screen); decide the
  default layout once the inventory and ability bar exist.
- Client-side prediction beyond inventory drags, where it makes sense (asked for by the user): e.g. Drop and Pick up,
  the run toggle, a chat line, later equipping and banking. The server's answer must always be able to correct it.
- Gear made or generated to fit our character models, body and leg clothing first (asked for by the user; step 10 only
  hangs rigid pieces on bones).
- Real cursor pictures, changing with what a click would do (CLAUDE.md pillar 5); the code-drawn badges were removed.
  Planned with Kenney's CC0 Cursor Pack (`docs/plans/done/2026-12-11-cursors-and-dev-tools.md`, part 1); moved here
  2026-12-11. The pack has to be downloaded by hand: the site refuses automated downloads.
- Bank: tabs (left out of the first version on the user's call), search, placeholders, noted items, gear presets.
- A maximum length for content names (items, NPCs, objects), checked by `content-check`, so that no label or tooltip
  runs on for a mile (raised by the user). The number is not decided.
- The make window (workbench, cookfire) will need a major rework once there are more recipes. To be decided when the
  number of things it must list is known (the user's call to wait).

- Run energy: the user is unsure it should exist (run is on by default since 2026-12-09). Options: keep it, drop it
  and let run be free, or tie it to something else. Decide with the world map below.
- A world map, opened from an icon on the minimap, in place of the run orb if run energy goes (the user's idea).
- Gathering, making and other skill loops as scripts, numbers included (decided 2026-12-09; the direction and the
  `gather(...)` shape are in `docs/design/scripting.md`). First needs player-bound events and `random`, which combat brings.
- Hot reload of content data (TOML) on a dev server, so tuning numbers needs no restart.

## Client scripting to come
The user wants it eventually: interface behaviour in Luau, with an API like the server's and the same typed tooling.
Panels are GDScript until then.

## Server scripting to come
The aim (the user's, 2026-12-08): most game content scriptable eventually, with the basic, core systems built in
(movement, the tick, item transactions, XP maths, persistence, the protocol). Candidates, each taken up when content
first needs it:
- Shops: what is on the shelf, prices, who may trade, restocking.
- Banks: fees, requirements, refusals.
- Items: using one item on another or on a thing, eating, special actions.
- Objects: searching, doors, levers, anything with its own rules.
- Areas and time: entering a place, world events, schedules.
- NPCs: daily routines, reactions, special attacks, conditional drops.
- Skills: random events, depletion rules, special resources.
- Death, respawn and travel.

From the user's playtest of 2026-12-08:

- Shop: lay the panel out wider than tall (the game is for desktop).
- Shop: a faint round "unavailable" mark over items the shop won't buy; dimming alone can lose some items against the
  window.
- Shop: show the picked item's examine text under its name in the footer.
- Bank: lay the panel out wider than tall; later make it resizable.
- Ground item names look off-centre from some camera angles; keep them centred over the model as seen from the camera.
- Login takes about 7 s from the editor (F5). Times per step: interface 59 ms, **server start and connect 5506 ms**,
  login 208 ms, map build 1017 ms, first frame 96 ms. The same server start took about 0.1 s in command-line runs; the
  cause of the difference is not known yet. Starting the server before Play is one option (asked about by the user).
- Dialogue window: make it movable, ideally edited like the other windows (asked for by the user). At its fixed spot it
  also covers part of the Messages window.

## Open world: streaming areas (decide when the second area is built)
Idea: the world is a grid of 64 x 64 squares (as now). The server already holds collision and spawns for all of them;
the client keeps a 3 x 3 ring of square scenes loaded around the player, loads the next ones with
`ResourceLoader.load_threaded_request` and frees the far ones with some hysteresis, so there are no loading screens
after the first. Keep authoring as it is (one hand-built scene per area, exported by the map exporter, which already
refuses overlaps). Add budgets to `map_export -- --check` (triangles, draw calls, lights per square), `visibility_range`
on far props and fog to hide the streaming edge. Not needed before there is a second area to walk to.

## The world beyond the slice (`docs/world/world-map.md`)
Regions, travel and the build order are in `docs/world/world-plan.md`; its frame was settled on 2026-12-09. Technical
work it needs, after Milestone 1: square streaming on a thread, per-square budgets in the map check, far landmarks at
their true positions (replacing the fixed skyline ring in `horizon.gd`), uncapped levels and pockets below ground, stairs, ladders and lifts between planes, the Line trams, region data with names
shown on entry, a biome brush in the map palette dock, faction reputation as a word per faction, and PvP inside the
Cordon behind a single switch.

Interface ideas, not scheduled (the UI is being rebuilt): death screen presentation, world map, friends and trading, chat tabs, settings and
accessibility, bank tabs and search, saved layouts, XP tracker, loading screens, accounts.

Terrain height parts 3 and 4 (cliff faces, bank dressing, bridges to walk under;
`docs/plans/done/2026-12-10-terrain-height.md`).

Left out of combat part 4: a scripted special attack, incursions, the combat triangle, a ranged style choice, recovering
nails, creatures that shoot.

## Travel and text (from the Line trams, 2026-12-13)
- A trip skip, if watching 40 seconds of rail gets old. The ride is at three times running speed, shown live.
- Tram sounds, a fare (with the Exchange), shared scheduled trams for multiplayer (the called car is per rider).
- Passing trams run along the row y 45 by a constant in `tram_fleet.gd`; read the rails from the map when a second line exists.
- Localization, done thoroughly: every player-facing string (content TOML, Luau scripts, the client's GDScript and the
  server's messages) needs a key and a table before a second language. Decide the scheme before the next big text pass.
- Staged new-player interface: a new character starts with only the minimap, chat, ability bar and a ribbon holding
  Inventory and Options; story beats or first use add the rest. Needs a saved "unlocked windows" var (diff review). See
  `docs/plans/2026-12-14-interface-rs3-blend.md`.
- More Pleasant Acres quests (and XP rewards once scripts can award XP): a separate plan, after the interface work.

- **Quest page header and requirements:** giver, region, difficulty and length, and requirements with ticks (red when unmet) on the quest page. Needs that data in `quests.toml` first. (Part of the approved journal rework, 2026-12-14; the rest is built.)
- **Sound for the cards:** a chime for a level and a stamp or buzz for a finished quest, once there is an audio system (`level_card.gd` and `quest_card.gd` are where it would go).
- **Quest card per-region house style** (hoa notice, rail board, scrap sign) and a pulse on the Skills tile at a level-up: after each region's tone is decided.
- **Quest map pointer:** a "show me" marker for a quest's next step. Needs the world map. (Asked for 2026-12-14, parked.)

## Jig follow-ups (parked 2026-12-14, until M3 is done)
- **Watch scenarios play out:** `studio watch <scenario>` and a Watch button in the Jig dock start the dev server with the
  scenario's fixture and seed. A driver in the server plays the steps as real intents for the logged-in character at the
  100 ms tick, so the client renders it as a normal session. Needs: the scenario runner turned into a tick-by-tick stepper,
  a speed multiplier on top of `::tick pause|step|resume`, and a client that is the character with input locked (a
  spectator view comes later). A watched run can differ from the CI run (the live world's RNG and tick history), so
  start it on a fresh server with the scenario's seed.
- **Scenarios tab in the Jig dock:** list, run all or one (`studio test --scenarios --json`), a step-by-step timeline
  view of a failure, double click opens the TOML. The runner should report the failing step's line in the file first.
- **Scenario negative path:** inventory full (a `salvage_inventory_full` scenario), and a stronger `combat_basic` that
  proves the dog dies.
- **Content Explorer grid view and previews:** a List/Grid toggle remembered per kind (Items default to Grid; kinds
  without previews keep the list and the button is disabled). Items can use `client/icons/` already; NPCs and objects need
  a thumbnail render step like `render_item_icons.gd`, cached. Godot's `ItemList` icon mode is the cheap way to build it.
  (Asked about 2026-12-14; the list with sorting, "Unused" and "By file" is what shipped.)
- **Quest Lab: save a run as a scenario:** a button in the Quests tab that writes the run's fixture and steps to
  `server/tests/scenarios/<name>.toml` (parked 2026-12-15). The runner has no record of the steps a player took in a
  playtest, so this starts from a scenario that already exists.
- **Quest Lab: fixture editor and a fuller playtest:** set levels, items and the starting stage in the tab and run them
  as a scenario or as a playtest. Today the playtest only sets the var and teleports to the stage's first step place
  (`--cmd=`). Also: keep the amber "moves seen" arrows between sessions (parked 2026-12-15).
