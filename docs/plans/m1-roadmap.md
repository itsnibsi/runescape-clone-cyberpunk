# Milestone 1 roadmap (draft for approval)

Status: **approved 2026-12-06** (step order accepted). The first-session ordering was not recorded in the repo; this
rebuilds it from CLAUDE.md §10 and what the finished steps showed. Each step gets its own plan in `docs/plans/` and is
approved before coding (CLAUDE.md §11).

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

## Proposed next, in order
7c. **Yard look pass** (`2026-12-07-yard-look-pass.md`): free art pipeline, stylised look, evening light.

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
12. **Skills loop** (`2026-12-08-skills.md`; parts 1 and 2, gathering and making, done). Salvaging, Fabrication, Fishing, Cooking: gather, craft, XP, level requirements, skill panel.
13. **Combat.** Ability bar, global cooldown, adrenaline, accuracy and damage, NPC AI (aggro, leash), drop tables, death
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
- **Scope check against CLAUDE.md §10.** Everything above maps to a checkbox there; nothing is added beyond the slice.
