---
status: in-progress
milestone: m3
depends: []
updated: 2026-12-15
---
# Milestone 3: Jig (`tools/studio` & Godot Editor Suite)

Status: Items 1-8 and 11 are done for now (2026-12-15; what each left out is in the backlog). Open: 9 (World Doctor: built, waits for your play check of the World tab), 10 (Worldsmith hierarchy and profiler), 12 (Simulation Lab).
Origin: the Jig proposal ([archive](../archive/2026-12-14-jig-proposal.md), 61 KB: read one section, never whole), adapted to the project's settled architecture and decisions below.
Predecessor work: close out remaining [m2-roadmap.md](done/m2-roadmap.md) F5 performance verification and Steps 3–5 of [2026-12-14-dev-tools-overhaul.md](done/2026-12-14-dev-tools-overhaul.md) alongside Phase 0.

## Settled overrides over the Jig proposal (2026-12-14)
- **Toolchain pins:** upgrade to latest stable versions across the stack (Godot 4.8, Rust 1.100.1+, `gdext`, `cargo-nextest`, `insta`, `proptest`, `taplo`, `luau-lsp`, `stylua`), verified before pinning (`docs/tech/versions.md`).
- **Tick clock:** keep the **100 ms fixed server tick / 600 ms (6-tick) beat** (ADR 0010, `shared/src/constants.rs`), not a 600 ms tick. All Scenario Runner clocks and Trace Deck timelines measure 100 ms ticks grouped by 6-tick beats.
- **Unified CLI (`tools/studio`):** wrap `content-check`, the former PowerShell check and Godot scripts, and CI/dev checks into one cross-platform Rust CLI (`tools/studio`, binary `studio`), keeping `CLAUDE.md`'s rule against `"Rustbloom"` in crate/binary names.
- **UI v1 finished -> UI Atlas is UI v2:** existing M2 UI plans (`done/2026-12-13-interface-restyle-and-windows.md`, `done/2026-12-14-interface-rs3-blend.md`, `done/2026-12-14-combat-xp-quest-interface.md`, `done/2026-12-14-celebrations.md`) are marked finished as UI v1. Jig UI Atlas evolves `ui_theme.gd` and panels into UI v2 (Theme Type Variations + composable widgets + Gallery/Inspector/regression).
- **Content & scripts layout:** reorganize `content/scripts/server/` by **category** (`quests/`, `npcs/`, `objects/`, `skills/`, `shared/`), and co-locate per-quest definitions in `content/data/quests/<name>.toml` (keeping `content/data/core/vars.toml` for engine globals, and leaving `client/` paths intact).
- **Quest representation:** keep authoritative Luau + persisted `i32` vars (no SQLite schema/migration change needed yet). Extend `quests` TOML with optional named `[quest.<k>.stages]` mapped to `i32`, auto-implied `var.<k>` when `var` is omitted, journal metadata (`region`, `difficulty`, `length`, `requires`), typed `Stage.<k>.*` in `server.d.luau`, and a clean `shared/quest.luau` (`Quest.bind` + stage-dispatch table) convention.

## First vertical slice gate (`crossing`)
Phases 0–2 are gated on proving one end-to-end creator workflow on **The level crossing** (`var.crossing`):
- [ ] Inspect `quest.crossing`, `var.crossing`, involved NPCs/items, and Luau references in Content Explorer.
- [ ] Visualize the quest stage graph and dialogue branches in Quest Lab without a separate quest engine.
- [ ] Run deterministic happy-path and failure-path simulations (`TestWorld` + 100 ms clock + seeded RNG + SQLite save/reload).
- [ ] View the executed event timeline and Luau instruction budgets, and safely hot-reload scripts (`::reload`).
- [ ] Launch one-click playtest at `crossing` (`studio` / `godot`) with a character fixture and pass automated CI checks.

## Separated work items (in priority order)

### Priority 0 — Critical (Foundation & Vertical Slice)
1. [x] **Toolchain pins & test crates** (`done/2026-12-14-studio-toolchain-pins.md`) — Godot 4.8, Rust latest, `cargo-nextest`, `insta`, `proptest`, `taplo`, `stylua`, `luau-lsp`, CI matrix.
2. [x] **`tools/studio` CLI & TOML schemas** (`done/2026-12-14-studio-cli-and-schemas.md`) — unified Rust CLI replacing loose PowerShell wrappers, `--json` diagnostics (`RB-CONTENT-*`), Taplo schemas.
3. [x] **Jig `EditorPlugin` shell** (`done/2026-12-14-jig-plugin-shell.md`) — Godot editor dock, dashboard, clickable file/line diagnostics, `studio` bridge.
4. [x] **Deterministic Scenario Runner & library** (`2026-12-14-scenario-runner-and-library.md`) — `TestWorld` test clock, seeded RNG, isolated SQLite fixtures, core CI gameplay scenarios.
5. [x] **Scripts layout, semantic check & Content Explorer** (`done/2026-12-14-content-layout-and-explorer.md`) — category-based `content/scripts/server/` + `shared/` `require`, deep `content-check`, Content Explorer + dependency graph + templates.
6. [x] **Quest Lab vertical slice** (`done/2026-12-14-quest-lab-vertical-slice.md`) — `quests.toml` stage aliases & metadata, read-only Quest Graph, Quest Simulator, event timeline, safe `::reload`.

### Priority 1 — High (UI v2 & Worldsmith)
7. [x] **UI Atlas v2: widgets, Theme Variations & Gallery** (`done/2026-12-14-ui-atlas-v2-widgets.md`) — composable UI widgets, Theme Type Variations, Settings scale + item diff, upgraded Gallery.
8. [x] **Runtime UI Inspector & visual regression** (`done/2026-12-14-ui-inspector-and-visual-regression.md`) — click-to-inspect overlay, layout/clipping diagnostics, screenshot regression, `GdUnit4` spike.
9. [ ] **Worldsmith: named anchors & World Doctor** (`2026-12-14-worldsmith-anchors-and-doctor.md`) — unified `PLACES`/`dev/marks.toml` anchors, connectivity/spawn/reachability/station/chunk checks with viewport focus.
10. [ ] **Worldsmith: hierarchy, overlays & route profiler** (`2026-12-14-worldsmith-editor-and-profiler.md`) — area hierarchy dock, debug layers, spatial templates, 16.67 ms vs 100 ms profiler + Junction-to-Acres benchmark.

### Priority 2 — Medium (Observability & Balance)
11. [x] **Trace Deck: commands, entity inspector & repro bundles** (`done/2026-12-14-trace-deck-and-repro-bundles.md`) — unified `::` registry/autocomplete, live Entity/Player/Tile inspector, tick/beat timeline, `--record` / `::trace capture`.
12. [ ] **Simulation Lab: Combat, Loot & Progression Labs** (`2026-12-14-simulation-balance-labs.md`) — headless encounter DPS/TTK, N-kill drop distribution, and skill/recipe bottleneck reports.

### Priority 3 — Later (Phase 6, park until Phases 0–5 prove out)
- Simple structured dialogue/objective visual editing, reusable dialogue/world composition templates, batch TOML editing, standalone asset catalog viewer, localization string audits, full multi-resolution UI visual regression suite.

## Explicitly NOT in Milestone 3 (proposal §13)
- No node-based visual scripting language competing with Luau.
- No standalone external map editor replacing `client/addons/map_export`.
- No rewrite of the TOML + Rust + Luau + SQLite content/simulation architecture.
- No separate bespoke desktop app outside Godot + `tools/studio`.
- No dev/debug/simulation commands or `arena` assets shipped in release builds.
- No multiplayer/Exchange/crew creator tooling before those gameplay milestones arrive.
