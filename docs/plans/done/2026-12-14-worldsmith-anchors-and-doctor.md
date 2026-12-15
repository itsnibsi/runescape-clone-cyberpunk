---
status: done
milestone: m3
depends: []
updated: 2026-12-15
---
# Jig 4a: Worldsmith — named spatial anchors and World Doctor

Status: Approved by me (decision log). Slice 1 built: reachability check (`RB-CONTENT-014`, in `content-check`, so CI runs it). Not yet: anchors, `studio world-doctor`, Jig World tab, height/collision/chunk checks.
Goal: establish stable named spatial anchors across the world and build **World Doctor** to catch structural world/map bugs automatically before manual playtesting.

## Scope
- **Named spatial anchors (`content/` + `shared/src/commands.rs` + `dev/marks.toml`):**
  - Unify built-in `PLACES` and developer bookmarks (`dev/marks.toml`) with stable authored anchors (`junction.bank`, `junction.salvage_yard`, `cokeworks.job_board`, `pleasant_acres.station`, `pleasant_acres.clinic`, etc.).
  - Allow `::tele <anchor>`, `--at=<anchor>`, and Scenario Runner actions to reference anchors instead of hardcoded tile coordinates.
- **World Doctor (`studio world-doctor` + Jig `World` tab):**
  - Extend `map_export` + `shared::map` validation into a full structural audit across all exported squares and authored scenes:
    - **Connectivity:** key anchors, doors, stairs/ladders, and quest destinations are path-reachable.
    - **Spawns & interactables:** NPC spawns do not overlap solid collision; every interactable object/NPC has at least one valid adjacent approach tile.
    - **Collision & height:** invalid height transitions, solid geometry without collision, or walkable solids.
    - **Line stations & landmarks:** tram platform tiles, board reachability, and landmark bounds are valid.
    - **Chunks & assets:** exported `.toml` matches `.tscn` and all placed piece models exist.
  - Emit clickable `RB-WORLD-*` diagnostics; clicking an issue in Jig focuses/selects the offending tile or node in the Godot 3D editor viewport.

## Tests and checking
- Rust tests on intentional broken test map fixtures verifying World Doctor catches blocked entrances, NPC-in-wall spawns, unreachable interactables, and broken tram routes.
- `studio world-doctor` passes on all committed `content/maps/` squares and runs in CI.

## Log
- 2026-12-15 (status before the spring clean): **proposed 2026-12-14, waiting for approval.** Part of [m3-jig.md](m3-jig.md) (Priority 1 — High). Depends on `2026-12-14-jig-plugin-shell.md` and `2026-12-14-dev-tools-overhaul.md` Steps 3–5.
- 2026-12-15: slice 1: `tools/content-check/src/world.rs`, flood fill from start and Line stations over NPCs, items, usable objects; 108,913 tiles reached on the real maps, none stranded.
- 2026-12-15: you confirmed the World tab play check (after the stale-maps fix). Done.
