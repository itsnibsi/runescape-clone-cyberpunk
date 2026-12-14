# Milestone 1 roadmap

**Milestone 1 is complete (2026-12-11).** Status: **approved 2026-12-06** (step order accepted). The first-session ordering was not recorded in the repo; this
rebuilds it from the definition of done and what the finished steps showed. Each step gets its own plan in `docs/plans/` and is
approved before coding (see `docs/engineering/workflow.md`). Finished plans are in `done/`. This file is the sole source of truth for milestone status and next-step sequencing.

## Definition of done
One small, hand-built area in the **rust-belt starting region**: a rail-junction town, a salvage yard, a
river or canal, and the edge of a forest. Definition of done:

A checked box means the entire criterion is implemented and verified, including in-game acceptance where required.
Italic notes report implementation progress and may describe work that is only partial; they do not mark the whole
criterion complete.

- [x] Client launches, starts the local server, and logs into a character (simple local account).
      _Done (steps 3-5): launches, starts the local server, logs in by character name (login screen), characters are created on first login._
- [x] Point-and-click movement with pathfinding, walk and run, camera controls, minimap.
      _Done (step 7e): minimap with click to walk, compass and run orb. The other orbs come with their systems._
- [x] Right-click menus, examine, cursor and hover feedback, the 600 ms beat with immediate response and smooth interpolation.
      _Done (step 8): right-click menus, examine, hover highlight, tick interpolation. Accepted 2026-12-11 with cursor pictures
      moved to `docs/backlog.md`._
- [x] RS3-style movable, lockable windows: inventory, equipment (gear + implant tabs), skills, quest
      journal, ability book, 1 ability bar, chat/game messages, minimap and orbs, with saved layout.
      _Done so far (step 9, part 1): the window manager and saved layout, with minimap, messages and empty inventory and skills panels. The steel look is on (part 2), and public chat (part 3). All of them are in, with the implant tab and charge orb; passed in play._
- [x] Bank and a shop. (Bank tabs are for later.)
      _Done (step 10, parts 3-4): the bank and Bel's general store._
- [x] **4 non-combat skills:** Salvaging → Fabrication (gather → craft loop), Fishing → Cooking.
      _Done (step 12, parts 1-2): all four, XP, levels, the skills window and the make window._
- [x] **Combat:** Attack, Strength, Defence, Ranged, Constitution; ability combat with adrenaline, GCD and
      ~8 abilities; 3–4 NPC types with drop tables; death and the recovery cache.
      _Done (step 13, four parts), with aggression and the Yard Guard; passed in play 2026-12-11._
- [x] **At least 1 implant** equippable alongside gear, with a passive and an active ability.
      _Done (step 14): the Grip Brace and Clamp, from Dr. Lask; passed in play 2026-12-11._
- [x] **One quest** (5–8 steps) using dialogue, choices, items, a small fight and a skill check, all in Luau.
      _Done so far (step 11): server scripting, dialogue with choices and items, and Mara's
      errand. The level crossing (choice, items, fight, Salvaging check) is built too; both played and passed 2026-12-11._
- [x] Ground items, XP drops, level-up messages.
      _Done (steps 10 and 12): inventory, ground items, equipment, XP drops and level-up messages._
- [x] Persistence to SQLite: logging out and back in restores everything.
      _Done so far: position and run energy (save on leave, every minute, on shutdown; survives restart and kill). The interface layout, inventory, equipment and vars too. Skill XP too (step 12)._
- [x] Dev tools (below). Builds on Windows, Linux and macOS.
      _CI builds and smoke-tests all three. `::spawn`, `::tick`, the overlays and the Settings window accepted 2026-12-11
      (`done/2026-12-11-cursors-and-dev-tools.md`)._

**The Exchange, multiplayer, crews, Construction, Netrunning and the other regions are after the slice.**
Park ideas in `docs/backlog.md`.

### Dev tools (build alongside the slice)
- Admin commands in dev builds: `::tele`, `::item`, `::setlevel`, `::spawn`, `::var`, `::reload`, `::tick`
  (step/pause).
- Debug overlays: tile grid, collision flags, path preview, entity IDs, interest radius, tick timing.
- `content-check` CLI (also runs in CI).
- Structured logging (`tracing`) with per-tick timing; warn when a tick exceeds its budget.

## Next
What is built passed in play (`done/2026-12-11-playthrough.md`). The theme is in; implants (`done/2026-12-11-implants.md`) are done. The design books are proposed in `2026-12-11-design-books.md`.
Step 13, combat (`done/2026-12-08-combat.md`), is done: part 1, a fight, is done. Part 2, death and the recovery cache
(`done/2026-12-10-combat-death.md`), is done. Part 3, abilities
(`done/2026-12-10-abilities.md`), is done. Part 4
(`done/2026-12-11-combat-ranged.md`), Ranged, aggression and the Yard Guard, is done. Terrain height parts 1 and 2
are done; dressing and bridges you walk under (parts 3 and 4 of `done/2026-12-10-terrain-height.md`) are not built.

Approved, waiting for its moment: shared panel parts (tab row, button without keyboard focus, the frame of a
middle-of-screen panel, an item's name and examine text for menus). Do it first when a fourth middle-of-screen panel
is wanted or the make window is reworked.

## Done
1. **Workspace scaffold** (`2026-12-06-workspace-scaffold.md`): Cargo workspace, Godot project, CI, ADRs.
2. **Shared core** (`2026-12-06-shared-core.md`): XP curve, coordinates, collision, BFS pathfinding, protocol skeleton.
3. **Tick loop and first connection** (`2026-12-06-server-tick-loop.md`): deterministic 600 ms world, TCP listener,
   handshake, walking.
4. **Client connection and interest management** (`2026-12-06-client-connection-and-interest.md`): client session,
   interpolation, local server launch, dev world scene.
5. **Accounts, characters and persistence** (`2026-12-06-accounts-and-persistence.md`): name login, SQLite characters, save on
   leave, autosave and shutdown, login screen.
6. **Content pipeline** (`2026-12-07-content-pipeline.md`): TOML definitions, the `content-check` CLI, the numeric-ID lock
   file, var declarations.

7a. **Map format and exporter** (`2026-12-07-map-format-and-exporter.md`): authored area scenes, export, derived
    collision, test yard.
7b. **Data-driven client and map palette** (`2026-12-07-map-data-client-and-palette.md`): piece catalogue, map squares,
    fingerprint at login, palette dock.

## Historical implementation sequence
Step 9, the UI framework, is built: windows (`2026-12-07-ui-windows.md`), the steel look (`2026-12-07-ui-look.md`) and
chat (`2026-12-07-chat.md`, done).
7d. **The first area** (`2026-12-07-first-area.md`, done).
7e. **Minimap** (`2026-12-07-minimap.md`, done).
8. **Interaction layer** (`2026-12-07-interaction-layer.md`, done): right-click menus, examine, hover cursors, Mara,
   walk-then-act, run energy.
8b. **Rigged characters** (`2026-12-07-rigged-characters.md`, done): animated CC0 people with idle, walk and run on a
    shared skeleton, replacing the simple figures.
9. **UI framework.** Theme and 9-slice "worn diegetic tech" frames, window manager (movable, resizable, lockable,
   tabbed), layout persistence on the server, chat and game messages.
10. **Items, inventory, equipment, bank, shop, ground items**, in four parts: items, inventory and ground items
    (`2026-12-07-items-inventory.md`, done); then equipment (`2026-12-08-equipment.md`, done); bank (`2026-12-08-bank.md`, done; tabs and noted items later); shop (`2026-12-08-shop.md`, done). XP drops
    and level-up messages moved to step 12, where XP first appears.
11. **Luau server scripting** (`2026-12-08-luau-scripting.md`, done): `mlua` sandbox with instruction budgets,
    suspendable dialogue scripts, typed API (`.d.luau` generation), hot reload in dev builds, dialogue window, Mara's
    errand.
12. **Skills loop** (`done/2026-12-08-skills.md`; parts 1 and 2, gathering and making, done). Salvaging, Fabrication, Fishing, Cooking: gather, craft, XP, level requirements, skill panel.
13. **Combat.** Part 1, a fight, is done (`2026-12-09-combat-fight.md`). Ability bar, global cooldown, adrenaline, accuracy and damage, NPC AI (aggro, leash), drop tables, death
    and the recovery cache; Attack, Strength, Defence, Ranged, Constitution.
14. **Implants.** One implant with a passive and an active ability, capacity budget, charge.
15. **The quest.** 5-8 steps with dialogue, choices, items, a small fight and a skill check, all in Luau.
16. **Dev tools and polish.** Admin commands (`::tele`, `::item`, `::setlevel`, `::spawn`, `::var`, `::reload`, `::tick`),
    debug overlays, per-tick timing UI, packaging for all three OSes. The admin commands and overlays grow alongside
    steps 5-13 as each system needs them; this step finishes what is missing.

## Risks and open questions
- **Order of 6-9.** Content, map, interaction and UI depend on each other. The order above gets data first, then a world
  to put it in, then the interaction and UI layers on top. UI could move earlier if you want a nicer-looking client sooner.
- **The map exporter and the first area are the biggest unknowns** (Godot editor plugin plus CLI, collision authoring). A
  throwaway spike before step 7's plan would de-risk it.
- **Art.** Real character models, terrain kits and item icons need the third-party asset pipeline
  (`assets/THIRD_PARTY.md`, CI check). First needed in step 7; the icon renderer in step 10.
- **Scope check against the definition of done.** Everything above maps to a checkbox there; nothing is added beyond the slice.
