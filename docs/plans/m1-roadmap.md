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

## Proposed next, in order
5. **Accounts, characters and persistence.** Local account and character creation at login, `sqlx` repositories
   (`AccountRepo`, `CharacterRepo`), save on logout and on an interval, snapshot schema versioning. Closes
   "logs into a character" and the persistence checkbox for what exists so far (position, later inventory and skills). The
   item audit log moves to step 10, where items first exist.
6. **Content pipeline.** TOML definitions (items, NPCs, objects, vars) validated by Rust structs, the `content-check`
   CLI, the numeric-ID lock file, var declarations (varp/varbit style). Everything after this refers to content by
   stable string keys.
7. **Map and world.** The Godot-to-server map exporter (collision flags, object placements, NPC spawns, zone metadata),
   the first hand-built rail-junction area (with its short area design doc), terrain on the client, minimap. Replaces the
   demo map and the dev grid.
8. **Interaction layer.** Right-click menus with coloured names and levels, examine text, hover cursors, queued
   walk-then-act interactions, run energy. Needs objects and NPCs from steps 6 and 7.
9. **UI framework.** Theme and 9-slice "worn diegetic tech" frames, window manager (movable, resizable, lockable,
   tabbed), layout persistence on the server, chat and game messages.
10. **Items, inventory, equipment, bank, shop, ground items.** 28 slots, stacking and notes, equipment slots, bank tabs,
    NPC shop with restock timers, XP drops and level-up messages.
11. **Luau server scripting.** `mlua` sandbox with instruction budgets, suspendable dialogue and quest scripts, typed
    API (`.d.luau` generation), hot reload in dev builds, dialogue UI.
12. **Skills loop.** Salvaging, Fabrication, Fishing, Cooking: gather, craft, XP, level requirements, skill panel.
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
