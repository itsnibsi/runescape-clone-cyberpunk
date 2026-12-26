# System map

One line per system: what it does, where it lives, design doc. Keep it current. Paths are from the repo root;
`world::x` is `server/src/world/x.rs`, `ui/x.gd` is `client/scripts/ui/x.gd`.

## The crates and folders
| Where | What | Doc |
|---|---|---|
| `shared/` | used by server, client extension and tools: constants, branding, `xp`, `coords`, `collision`, `pathfinding`, `protocol`, `content`, `map` | `docs/design/pathfinding.md`, `protocol.md` |
| `server/` | headless server; the authority on all rules | `tick-order.md` |
| `client-ext/` | Rust GDExtension: `session` (pure-Rust client: `Session`, `EntityTable` interpolation, `LocalServer` child process), the `GameConnection`, `ContentLibrary` and `NameRules` nodes | ADR 0005 |
| `client/` | Godot project: `main.gd` (start and smoke modes), `scripts/world_view.gd` (the world scene: input, camera, each frame), `scripts/server_news.gd` (what the server says, one function an event), `scripts/world_ui.gd` (makes the windows), `scripts/tile_space.gd` (tiles to world, north is -z), `scripts/ui/` | `docs/design/interface.md` |
| `content/` | `data/` (TOML definitions), `scripts/server/` (Luau rules), `maps/` (one file per map square), `zones.toml`, `regions.toml`, `anchors.toml`, `ids.lock`, `schemas/` | `docs/design/content.md` |
| `tools/` | `studio` (the CLI, ADR 0021), `content-check`, `sim` (balance labs), `blender/` and `audio/` (asset generators) | `commands.md` |

## Server core
- Tick: `World::tick` in `world::mod` is a deterministic state machine; `server/src/tick.rs` paces it on its own thread and hands over `NetEvent`s (and answers `::tick`, `::trace`, `::speed`, `::reload maps`, `::reload data`: `world::reload`). `tick-order.md`, ADRs 0004, 0010.
- Network: TCP listener and handshake `server/src/net.rs`; wire messages `shared/src/protocol/`; who is logged in `server/src/online.rs`; command line `server/src/cli.rs`; a world from a content folder `server/src/setup.rs`. `protocol.md`.
- Persistence: repositories, `CharacterSnapshot` and the persistence actor in `server/src/persist/`; migrations `server/migrations/`; what goes into a save `world::save`. `docs/design/persistence.md`, ADR 0006.
- Backups and `--restore`: `server/src/persist/backup.rs`, `backup_names.rs`. The numbers page (`--metrics`): `server/src/numbers.rs`, `metrics.rs`. `design/persistence.md`, `guides/host.md`.
- Servers others can join: passwords and limits `server/src/access.rs`, certificates `server/src/tls.rs`, the client's side `client-ext/src/session/wire.rs`. ADR 0036, `docs/guides/host.md`.
- Dropped lines and taking a character over: `world::away`, the claims and the line at a full server `server/src/online.rs`, the tick runner's
  `hand_over`; tests `away_tests.rs`, `server/tests/realm.rs`. `protocol.md`.
- Copies of a place for one group: `content/instances.toml`, `shared/src/instances.rs`, `world::copies`; tests `copies_tests.rs`. ADR 0039.
- Whose kill and whose loot: `world::credit`; the rule is `kill_credit` in Luau. `combat.md`.
- Keeping order (operators' commands, `/report`): words `shared/src/social.rs`, the world's side `world::orders` (tests
  `orders_tests.rs`), the database's side `server/src/desk.rs`, bans that overtake a sign-in `server/src/tick.rs`; ranks,
  sanctions, reports and the log `persist/moderation.rs`; tests over sockets `server/tests/orders.rs`. `docs/guides/host.md`.
- Whispers, world channel, parties, `/who`, `/ignore`: commands `shared/src/social.rs`, rules `world::social`.
- Trading between players: `world::trade` (request, offers, the swap; tests `trade_tests.rs`), the paired save in
  `persist/actor.rs`, the window `content/ui/trade.toml` with `ui/trade_panel.gd`. `design/economy.md`.
- The Exchange: the pure book `world/exchange/book.rs` (matching, tax, limits), its world half `world/exchange/mod.rs` (checks, saves,
  views; tests and crash test `world/exchange_tests.rs`), numbers `content/exchange.toml` + `shared/src/exchange.rs`, storage
  `persist/offers.rs`, the clerk's script `scripts/server/objects/exchange.luau`, the window `content/ui/exchange.toml` with
  `ui/exchange_panel.gd`. `design/economy.md`.
- Interest: who sees what (radius 40, cell grid) `world::interest`, what is sent `world::views`. ADRs 0029, 0030.
- Load and route benchmarks: `server/src/loadtest.rs`, `server/src/bin/bench_tick.rs`, `bin/bench_route.rs`. `performance.md`.
- Tests: `server::harness::TestWorld` steps ticks; scenarios in `server/tests/scenarios/*.toml` (`server/src/scenario.rs`); map checks in `server/tests/` (`placement.rs`, `roads.rs`) and `shared/tests/` (`shipped_maps.rs`, `market_town.rs`).

## Scripting and content
- Scripts: Luau in `content/scripts/server/` asks the world to act; host `server/src/script/` (sandbox, budget, hot reload, API typings), talk side `world::dialogue` and `ui/dialogue_panel.gd`, per-creature runs (swing, hit) `world::runs`, NPC timers `world::timers`. `docs/design/scripting.md`, ADRs 0013, 0014, 0032.
- Content: definitions, validation and the id lock in `shared/src/content/`; CLI `tools/content-check`, which also writes the script typings and TOML schemas (ADR 0022). ADR 0007.
- Vars (quest state, varbits): `content/data/core/vars.toml`, `world::vars`.
- Quests: data `content/data/quests/`, script `content/scripts/server/quests/`; client `ui/journal_panel.gd`, `quest_book.gd`, `tracker_panel.gd`, `quest_card.gd`, `goals.gd`.
- Zones (safe rectangles): `content/zones.toml`, `shared/src/zones.rs`. ADR 0016.
- Regions (online stage 5, which map squares a region process owns): `content/regions.toml`, `shared/src/regions.rs`; validated by `content-check`. Gate/region realm channel and cross-region social routing: `server/src/realm/{gate,region,proto,wire,runner}.rs`; a region ticks in its own `region` process (`server/src/bin/region.rs`), spawned by the runner beside the gate binary (loopback + per-start token, ADR 0043); load bench `server/src/bin/bench_realm.rs`. `plans/2026-12-25-online-stage-5.md`.
- Developer commands: the list is `shared/src/commands.rs`; handled in `world::devtools`, `world::devplay`, `world::spawn`, `world::inspect`. `godot-tools.md`.

## Game systems
- Walking and interaction: paths `shared/src/pathfinding.rs`, movement `world::movement`, controls `client/scripts/mouse_look.gd` and `camera_rig.gd` (ADR 0040); walk-then-act `world::interaction`, `world::scene`, rule `shared/src/reach.rs`; client `scripts/interaction.gd`, `context_menu.gd`, `ui/hover_tip.gd`. `docs/design/interaction.md`.
- NPCs: wandering, routes, spoken lines `world::npc`; client `scripts/entity_view.gd`.
- Combat: rules in `content/scripts/server/combat/` and `shared/combat.luau`; engine `world::combat`; display copies and constants `shared/src/combat.rs`; client `ui/combat_panel.gd` (style, Auto retaliate), `ui/vitals.gd`, `ui/combat_hud.gd`, `scripts/hit_badge.gd`. `docs/design/combat.md`, ADR 0015, ADR 0041.
- Stats and skills: declared in `content/data/core/stats.toml` (`shared/src/stats.rs`); XP and levels `world::skills`. `docs/design/skills.md`.
- Gathering and making: scripts in `content/scripts/server/skills/` read `data.gather` and `[recipe.*.data]`, digging also `data.dig` (`dig.luau`) (engine side `shared/src/content/work.rs`); Make window `world::station`, `ui/make_panel.gd`, `ui/skills_panel.gd`.
- Contracts (Bounty Hunting): `shared/contracts.luau` (the table), `npcs/fixer.luau` (given, paid, dropped, markers), `skills/bounty.luau` (kills counted on `fell`); tests `server/src/world/bounty_tests.rs`.
- Containers and items: rows declared in `content/data/core/containers.toml` (`shared/src/containers.rs`, `inventory.rs`); carried and ground items and the audit log `world::items`; `ui/inventory_panel.gd`, `scripts/ground_items.gd`. `docs/design/items.md`, `economy.md`.
- Equipment: `world::equipment`; `content/ui/equipment.toml` with `ui/equipment_panel.gd`; worn gear drawn by `scripts/character.gd` from `client/models/neon/items/worn_*.tscn`.
- Combat legs and the triangle: `leg` on gear and fights (`shared/src/content/defs.rs`), `CombatStat::Leg`, `Combat.triangle` in `content/scripts/server/shared/combat.luau`. Implants were deleted (ADR 0042); Dr. Lask sells the brace as gear (`npcs/lask.luau`).
- Bank: `world::stored`, `scripts/server/objects/bank.luau`, `ui/bank_panel.gd`. ADR 0012.
- Shops: `content/data/shops.toml`, `scripts/server/shops/trade.luau` and `shared/prices.luau` (client copy `shared/src/shop.rs`),
  `world::shelf`, `ui/shop_panel.gd`.
- Death: the recovery cache `world::cache`, `scripts/recovery_cache.gd`.
- The Line (trams) and the new-character arrival: `world::ride`, `world::arrival`; `scripts/tram_fleet.gd`, `freight.gd`, `tram_car.gd`, `intro_cinema.gd`, `ui/departures_panel.gd`, `ride_overlay.gd`.
- Climbing (ladders, stairs): script `content/scripts/server/objects/climbing.luau`, tool-side mirror `shared/src/climb.rs`.
- Chat: rules `shared/src/chat.rs`, `world::chat`, `scripts/chat_box.gd`. Text markup: `shared/src/markup.rs`, `scripts/markup.gd`. Names: `shared/src/names.rs`, `scripts/login_screen.gd`.

## World, client and tools
- Maps: `content/maps/` is the source of the world; `shared/src/map.rs` derives collision; the client builds from the same files (`scripts/map_view.gd`); object definitions are the piece catalogue, models in `client/models/`; checks `client/addons/map_export/`. The look: `scripts/atmosphere.gd` (sky, fog, moon), `ground.gdshader`, `town_weather.gd`, `horizon.gd`; town life `client/life/*.json`; dressing by script `tools/mapkit/`. `docs/design/maps.md`, ADRs 0008, 0009, 0017.
- Neon kit: `tools/blender/neon/` builds `client/models/neon/`, materials swapped in by `scripts/neon_materials.gd`; `studio art neon`. `docs/design/neon-kit.md`, ADR 0035.
- Anchors (named places): `content/anchors.toml`, `shared/src/anchors.rs`. ADR 0027.
- Districts (dense places; the City): `scripts/district/` reading `client/models/city/district.json`; `scripts/whole_cutaway.gd`. `docs/design/maps.md` > District data, ADR 0036.
- Characters and creatures: `scripts/character.gd`, `client/models/characters/`, `models/neon/machines/` (creatures). `docs/design/characters.md`.
- Interface: window manager `ui/window_manager.gd`, `ui_window.gd`, `layout.gd`; theme `content/ui/base.toml` through `ui/ui_theme.gd` and `client-ext/src/ui_files.rs` (textures `client/tools/make_ui_textures.gd`); layout saved with the character. `docs/design/interface.md`, `ui-elements.md`, ADRs 0011, 0018. Being built: windows and themes as data in `content/ui`, read by `shared/src/ui/` (`docs/design/ui-format.md`, ADR 0033); the theme is in use; `ui/built_window.gd` makes a window from its file, so far the bank, the inventory and the shop; menus and messages come from `shared/src/ui/menu.rs`.
- Minimap and world map: `scripts/minimap*.gd`, `ui/world_map.gd`.
- Settings and dev views: `ui/options_panel.gd`, `scripts/preferences.gd`, `dev_view.gd` (`F1`), `dev_overlays.gd`, `dev_render.gd`, `ui_inspector.gd` (`::show ui`), `ui/plan_view.gd` (`::plan`).
- Workbench and gallery: `client/workbench.tscn` with `scripts/workbench/`; `client/gallery.tscn` with `scripts/gallery/`. `godot-tools.md` > Workbench.
- Data editor (`F6`): files, in-place writer, ids, undo, recovery and "used by" `shared/src/data_edit/`; binding `client-ext/src/data_document.rs`; window `client/scripts/editor/data/`. `docs/design/data-editor.md`.
- Interface editor (`F7`): edits on the text `shared/src/ui/edit.rs`, undo, journal and saving `shared/src/edited/` (shared with the data editor); binding `client-ext/src/ui_document.rs`; window `client/scripts/editor/ui/`. `docs/design/ui-editor.md`.
- Map editor (`F4` in a developer build): document, writer, checks and undo `shared/src/map_edit/`; binding `client-ext/src/map_document.rs`; window, tools and panels `client/scripts/editor/` (its `README.md`). `docs/design/map-editor.md`, ADR 0034.
- Jig (editor panel): `client/addons/jig/`; runs `studio` and shows its JSON. ADRs 0023, 0026.
- Repro bundles: `server/src/repro.rs`, `server/src/bin/replay.rs` (`studio replay`). `commands.md`.
- Balance labs: `tools/sim` (`studio sim`); world checks `tools/content-check/src/world.rs`, layout lint `layout.rs`.
- Item art: `tools/blender/neon/items.py` (models in `client/models/neon/items/`), `client/tools/render_item_icons.gd`, icons in `client/icons/`. Licences: `client/assets/third_party/THIRD_PARTY.md`, `docs/design/assets.md`.

## Architecture
| Layer | Choice |
|---|---|
| Client | Godot 4.8, Forward+, desktop. Thin GDScript; Rust GDExtension (`gdext`, API level 4.7) for networking and shared logic |
| Server | Rust, headless. `tokio` for IO, a single-threaded deterministic world tick inside |
| Scripting | Luau through `mlua`, on the server. Client scripts are not built |
| Persistence | `sqlx`, SQLite now, Postgres-ready behind repository traits |
| Platforms | CI builds and tests Windows and Linux; macOS is untested (ADR 0020) |

Versions are pinned in `versions.md`; decisions are in `docs/tech/decisions/`.

- **Single-player** is the client starting the server binary as a child process on `127.0.0.1` with a local SQLite file.
  There is no offline code path.
- **The server is authoritative.** The client sends intents and never states positions, timings, counts or damage.
- **Ticks** are 100 ms, a beat is 6 ticks; all gameplay time is whole ticks, content states beats. One seeded RNG per
  world. The order within a tick is in `tick-order.md`.
- **The client** may show a result early; the server's answer wins. Movement interpolates between tick positions.
