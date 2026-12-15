---
status: in-progress
milestone: m3
depends: [2026-12-14-dev-tools-overhaul.md]
updated: 2026-12-15
---
# Jig 5a: Trace Deck — commands, live inspector, tick timeline, and repro bundles

Status: Approved by you ("10 and 11", 2026-12-15). Slice 1 built: capture and replay (`::trace capture`, `studio replay`). Not yet: autocomplete and command families, the entity/tile inspector, tracing spans and the timeline, the Jig Trace tab.
Goal: unify developer console commands, live runtime inspection, 100 ms tick / 600 ms beat tracing, and one-command bug reproduction bundles.

## Scope
- **Upgraded `::` Developer Console (`shared/src/commands.rs` + client console):**
  - Organize commands by family (`World`, `Items`, `NPCs`, `Skills`, `Quests`, `Vars`, `Scripts`, `Time`, `Perf`, `UI`) with autocomplete, argument suggestions, history, named presets, permission guards (dev-only), and copyable bug-report output.
  - Add missing families (`::world inspect`, `::script inspect`, `::trace capture`, `::ui reset`, `::tick step` beat/tick shorthands).
- **Live Entity, Player, and Tile Inspector:**
  - Click any NPC, player, or tile in a dev session (or attach from Jig `Trace` tab) to inspect live stats, AI/leash/aggro state, content definition + script links, inventory/implants/vars, or tile height/collision/nav/chunk data.
- **Tick & Beat Timeline (`100 ms` ticks, `600 ms` beats):**
  - Tag `tracing` spans and gameplay events with `tick_id`, `beat_id`, `entity_id`, `quest_id`, `script_rev`, `interaction_id`, `chunk`, and `correlation_id` (linking `interact -> dialogue -> Luau -> item -> var -> SQLite` in one trace).
  - Render expandable per-subsystem tick breakdowns (`Input`, `Players`, `NPC AI`, `Combat`, `Interaction`, `Pathfinding`, `World`, `Persistence`) in Trace Deck, extending `dev_view.gd` / `dev_graph.gd`.
- **Capture & Reproduce Bundles (`::trace capture` / `--record`):**
  - Export a portable `.zip` / `.json` bundle containing build ID, content hash, starting snapshot, RNG seed, command/intent log, structured trace, timings, and optional screenshot that `studio replay <bundle>` can re-run deterministically.

## Tests and checking
- Server tests for dev-only command gating and `::trace capture` bundle schema completeness.
- Replay test verifying a captured bundle reproduces the exact final world state and event log via `studio replay`.

## Log
- 2026-12-15 (status before the spring clean): **proposed 2026-12-14, waiting for approval.** Part of [m3-jig.md](m3-jig.md) (Priority 2 — Medium). Depends on `2026-12-14-scenario-runner-and-library.md` and `2026-12-14-dev-tools-overhaul.md`.
- 2026-12-15: slice 1: `server::repro` (Recorder, Bundle, replay), `server::setup` (one way to build a world, shared with `main`), `::trace capture`, `studio replay`. Tests: replay of a recorded session on the open map and on the real content with scripts, a live-runner capture replayed, a changed input caught. No change to the wire protocol or saves.
- 2026-12-15: `::trace stages` (tick time by stage group) and `::inspect [x y]` (tile, occupants, objects) added. Still not built: autocomplete and families in the chat line, click-to-inspect, correlation ids across a trace, the Jig Trace tab.
- 2026-12-15: `Tab` completion of `::` commands in the chat line (`ChatBox.complete`, smoke-tested). Command families, argument suggestions, history and presets are not built.
