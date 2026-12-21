# System map

One line per system: what it does, where it lives, design doc. Keep it current.

- `shared`: constants, branding, XP curve (`xp`), tile coords (`coords`), collision flags (`collision`), BFS pathfinding (`pathfinding`), protocol skeleton (`protocol`). `shared/`; docs: `docs/design/pathfinding.md`, `docs/tech/protocol.md`.
- `shared::content`: TOML definitions (items, NPCs, objects, vars, varbits, shops, recipes), validation and the id lock; `tools/content-check` is its CLI; data in `content/`. Docs: `docs/design/content.md`, ADR 0007.
- Scripting: `content/scripts/server/*.luau` run in `server::script` and ask the world to act (`server::world::dialogue`); vars in `world::vars`; window `client/scripts/ui/dialogue_panel.gd`; typings and content TOML schemas from `content-check` (ADR 0022). NPC timers and moving spots: `world::timers`. Docs: `docs/design/scripting.md`, ADRs 0013 and 0014.
- `server`: headless server; SQLite migrations (`server/migrations/`, opened by `server/src/persist/sqlite.rs`), Luau scripts (below).
- `server::persist`: repositories (`AccountRepo`, `CharacterRepo`), versioned `CharacterSnapshot`, persistence actor (ordered, coalescing, retrying); `server::online`: who is logged in. Docs: `docs/design/persistence.md`, ADR 0006.
- `server::world`: deterministic tick state machine (`World::tick`), player walking, run energy, NPCs (wandering, routes, spoken lines: `world::npc`) and walk-then-act (`world::interaction`, `world::scene`; rule in `shared::reach`; client side `client/scripts/interaction.gd`, `context_menu.gd`, `ui/hover_tip.gd`; `docs/design/interaction.md`); `server::tick`: paced tick thread, `NetEvent` handoff, budget warnings; `server::net`: TCP listener, handshake, per-connection tasks (ADR 0004); `server::world::interest`: per-recipient visibility (radius 40, hysteresis 1, cell grid: ADR 0030); load benchmark `server::loadtest` + `bin/bench_tick` (`docs/tech/performance.md`); `server::harness::TestWorld` steps ticks in tests. Docs: `docs/tech/tick-order.md`.
- `client-ext`: Rust GDExtension; smoke node `Hello`. `client-ext::session` is the pure-Rust client: `Session` (TCP handshake, reader thread, `ClientEvent`s), `EntityTable` (tick interpolation), `LocalServer` (spawns the server child). `GameConnection` is the polled Godot node over it (ADR 0005); `NameRules` shares the server's name validation with the login screen (`client/scripts/login_screen.gd`). `client/` is the Godot project: `client/scripts/world_view.gd` is the dev world scene (map view, orbit camera, click-to-walk, entity views); `client/scripts/tile_space.gd` maps tiles to world (north is -z).
- Districts (dense places; the City is the first): drawn by `client/scripts/district/` (`district.gd` from a data file, its parts `traffic`, `rail`, `sky_lanes`, `particles`, `ambient_sound`) with `whole_cutaway.gd`; checked by `server/tests/placement.rs`. The City's data: plan and checks git history, generator `axis_game.py`, models `tools/blender/axis_kit.py`, sounds `tools/audio/city_jingles.py`. Format: `docs/design/maps.md` > District data. Docs: git history.
- Content workbench: `client/workbench.tscn` and `client/scripts/workbench/`, models and effects on an empty floor with live reload. Docs: `docs/tech/godot-tools.md` > Workbench.
- Editor tooling: `client/addons/jig/` is a bottom panel that runs `studio` as a child process and shows its JSON (ADR 0023); `tools/studio` is the CLI (ADR 0021).
- Maps: `content/maps/*.toml`, one file per map square, is the source of the world (no scenes, no exporter since 2026-12-21; in-game editor planned in `docs/plans/2026-12-21-editor-1-spine.md`). Checks in `client/addons/map_export/`. `shared::map` derives collision for the server and `content-check`; the client builds the world from the same files (`client/scripts/map_view.gd`, `ContentLibrary` in `client-ext`); object definitions are the piece catalogue with models in `client/models/`. Docs: `docs/design/maps.md`, ADRs 0008-0009.
- The first area is the rail-junction town (`content/maps/`, around the origin); design in git history.
- Interface: movable, tabbed windows resizable from any edge, none hideable for now (`client/scripts/ui/`), edited from the `Esc` screen, which also logs out; the layout is saved with the character as text the server never reads; one steel theme (`ui/ui_theme.gd`, textures from `client/tools/make_ui_textures.gd`). Docs: `docs/design/interface.md`, ADR 0011.
- Chat: `Say` intent, rules in `shared::chat`, heard by those who see the speaker (`server::world::chat`); box in the Messages window (`client/scripts/chat_box.gd`). Docs: `docs/design/interface.md`.
- Items: slot container `shared::inventory`; carried and ground items, `::item` and the audit log in `server::world::items`; panel `client/scripts/ui/inventory_panel.gd`, ground items `client/scripts/ground_items.gd`; models from `client/tools/make_item_models.gd`, icons from `render_item_icons.gd`. Docs: `docs/design/items.md`, `economy.md`.
- Equipment: gear slots `shared::equipment`; equip, unequip and appearance in `server::world::equipment`; panel `client/scripts/ui/equipment_panel.gd`; gear drawn by `client/scripts/character.gd` from `client/models/worn/`. Docs: `docs/design/items.md`, `characters.md`.
- Stats: declared in `content/data/core/stats.toml` (`shared::stats::StatTable`; `StatId` is a stat's place in it); XP and levels in `server/src/world/skills.rs`. Gathering and making are scripts (`content/scripts/server/skills/`) reading `data.gather` on an object or NPC and `[recipe.*.data]` (the engine's reading of both is `shared/src/content/work.rs`); the Make window is `server/src/world/station.rs`, client `skills_panel.gd`, `make_panel.gd`. Docs: `docs/design/skills.md`, `scripting.md`.
- Bank: 240 stacking slots at the ticket office; `server::world::bank`, panel `client/scripts/ui/bank_panel.gd`, reach across counters in `shared::reach`. Docs: `docs/design/items.md`, ADR 0012.
- Settings window, debug overlays and rendering modes: `client/scripts/ui/options_panel.gd`, `preferences.gd`, `dev_overlays.gd`, `dev_render.gd` (kinds of thing are render layers 11 to 15); `::spawn` in `server::world::spawn`, `::hit`/`::hurt`/`::heal`/`::effect`/`::mark`/`::help` in `server::world::devtools`, `::tick` in `server::tick`. Docs: `docs/design/interface.md`.
- Repro bundles: `::trace capture` (answered by the tick runner, `server::tick`) records via `server::repro`; `studio replay` runs `server/src/bin/replay.rs` over `server::setup::build_world`. Docs: `docs/tech/commands.md`.
- Balance labs (turn lengths: `StatTable::turn_beats`, from each stat's `data`): `tools/sim` (`studio sim combat|loot|progression`; `chain.rs` walks recipe inputs back to their sources; `quest.rs` costs a quest's skill checks; `verify.rs` rolls seeded kills and gather turns through `World::sample_drops`/`sample_gather` and compares them with the labs) works averages out from the combat scripts' formulas (`ScriptHost::formula`) and the drop weights. World Doctor: `tools/content-check/src/world.rs` (`RB-CONTENT-014`, `RB-WORLD-001`; `studio world-doctor`); anchors `shared::anchors` (`content/anchors.toml`); ladder and stair landings `shared::climb`. UI inspector: `client/scripts/ui_inspector.gd` (`::show ui`).
- Dev view: `F1` overlay with frame, render, world, server tick, network and process figures (`client/scripts/dev_view.gd`, `dev_graph.gd`; `client-ext::session::meter`). Docs: `docs/design/interface.md`.
- Shops: data in `content/data/shops.toml`, a shared restocking shelf paid in Scrip; prices in `shared::shop`, `server::world::shop`, panel `client/scripts/ui/shop_panel.gd`. Docs: `docs/design/items.md`, `economy.md`.
- Minimap: drawn square map from the map files, compass and run orb (`client/scripts/minimap*.gd`). Docs: `docs/design/interaction.md`.
- Characters: animated CC0 people (`client/scripts/character.gd`, `client/models/characters/`) on one shared skeleton; motion state from `client-ext`. Docs: `docs/design/characters.md`.
- Versions: `docs/tech/versions.md`. Decisions: `docs/tech/decisions/`.

## Architecture
| Layer | Choice | Notes |
|---|---|---|
| Client engine | **Godot 4.7.x** (stable). Move to 4.8 once it is stable, after reading the migration guide | Forward+ renderer. Desktop only |
| Client code | **GDScript** for scene and presentation glue; a **Rust GDExtension (godot-rust `gdext`)** for networking, shared logic and the client Luau VM | Keep GDScript thin |
| Server | **Rust**, standalone headless binary | `tokio` for IO, with a **single-threaded deterministic world tick** inside |
| Shared code | Rust crate `shared` used by the server **and** the client GDExtension | Protocol, data definitions, pathfinding, collision formats, constants, XP math |
| Scripting | **Luau on both sides** via `mlua` (feature `luau`) | Server scripts = content; client scripts = interfaces/cutscenes (RuneTek RuneScript/ClientScript split) |
| Persistence | **`sqlx`, SQLite now, Postgres-ready** | Repository traits; same migrations for both backends where possible |
| Platforms | Windows, Linux, macOS | CI builds and tests Windows and Linux; macOS is untested until it is re-added (ADR 0020) |

**Always verify current versions** of Godot, `gdext`, `mlua`, `sqlx`, `tokio`, etc. before adding or upgrading
dependencies. Don't rely on remembered version numbers or APIs; check the docs or crates.io, and record
the chosen versions in `docs/tech/versions.md`.

### Process model
- **Single-player mode** = the client starts the server binary as a child process on `127.0.0.1` with a
  local SQLite file, then connects to it like any other client. There is no separate "offline" code path.
- **Online mode (later)** = the same server binary, Postgres, and an account/login service.

### Server rules
- **Authoritative.** The client sends *intents* ("walk to tile", "use option 2 on NPC #1234", "activate ability
  slot 3"). The server validates everything. Never trust client positions, timings, item counts or damage.
- **Tick loop.** Fixed **100 ms** server tick; game pacing is counted in **beats** of 6 ticks (600 ms). Each
  character has its own timers, so what it asks for starts on the next tick (ADR 0010). Within a tick, processing runs in a fixed, documented order
  (`docs/tech/tick-order.md`): input queue → scripts and timers → movement → combat → NPC AI → world updates →
  persistence flush scheduling → outbound sync. Deterministic for a given input and RNG seed.
- **RNG.** One seedable RNG per world (plus per-system streams if needed), so tests and replays are
  reproducible.
- **Time is measured in ticks.** All gameplay durations (cooldowns, respawns, skilling delays, poison, buffs)
  are whole numbers of ticks, never wall-clock milliseconds. Content data states them in beats.
- **Interest management.** Players receive updates only for entities in view range (RS-style ~15-tile radius,
  tunable). Build it now, even for single player.

### Client rules
- The client is a **renderer and an input device**. It should feel responsive despite the tick: it may show a result
  early (a walk animation, the destination mark, an item dragged to another slot), and the server's answer always wins.
- Movement **interpolates** between tick positions so it looks smooth while staying tick-true.
- All gameplay-relevant state comes from server messages.
