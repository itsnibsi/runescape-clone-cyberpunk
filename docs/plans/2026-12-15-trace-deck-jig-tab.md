---
status: in-progress
milestone: m3
depends: [2026-12-14-trace-deck-and-repro-bundles.md]
updated: 2026-12-15
---
# Jig 5b: Trace Deck tab, click-to-inspect and an entity inspector

Status: approved by you (2026-12-15). Steps 1 to 4 built; waiting for your play check of the tab. Slice 2 of [the Trace Deck plan](2026-12-14-trace-deck-and-repro-bundles.md): the pieces that exist as chat commands get a home in Jig, and the inspector learns about creatures and players. Spans, correlation ids and command families stay out (see Out of scope).

Goal: from the Jig panel, with the game running from F5, press a button to capture a repro, read the tick-stage report, or click something in the world and see what the server knows about it, without typing `::` commands. Also the answer to "Jig has no Trace tab".

## Steps (one commit each)
1. **Entity inspector on the server.** `::inspect` takes `npc <id>` and `player <id>` as well as a tile: for an NPC its definition key, position, health, aggro and leash state, current target, timers; for a player level, run energy, vars of the open quest, work, busy ticks. One `describe_entity` beside `describe_tile` in `server/src/world/inspect.rs`, lines only (no protocol change). Tests first: `world::inspect_tests` with a fighting NPC and a working player, checking the lines. Docs: `system-map.md`, `godot-tools.md`.
2. **Click to inspect.** In a dev session, `Alt`+click on a tile, NPC, object or player sends the matching `::inspect` through the normal chat path; the answer lands in Messages like any other command. Client change in `world_view.gd` only (the pick already exists for the examine menu). The server still decides; nothing new is trusted. Check: `studio godot world` plus a smoke assertion that `Alt`+click on an NPC sends the right line.
3. **Jig game link.** Generalise the gallery's debugger channel (`gallery_link.gd`, `gallery_model.gd`) into `jig_link.gd`: the editor tab sends a command string, a game-side autoload in dev builds sends it as chat and returns the GameMessages that follow within a few ticks. Reuses the Error Copy game-side hook rather than a second one. ADR 0026 records why the debugger channel and not a socket. Test: a model test (no editor) for the message round trip, as `gallery_model` has.
4. **Trace tab.** `addons/jig/trace_deck.gd`, added in `plugin.gd` with the others. Three parts: **Now** (buttons: Stages, Capture, Inspect at my feet; output pane with a Copy button), **Captures** (the `repro/*.json` list with tick and input counts, and a Replay button that runs `studio replay` through the bridge and shows pass or the first differing tick), **Pin** (the last inspector result, kept while you play). Disabled with a note when no game is running. Check: `studio godot jig` extended with the tab's assertions, a screenshot of the tab.
5. **Docs.** `docs/tech/godot-tools.md` section for the tab; the old plan's Status line; `m3-jig.md` item 11 gets its progress note.

## Risks
- The game must run as an F5 child of the editor for the debugger channel; a standalone game is not reachable. The tab says so rather than failing quietly.
- Output of `::trace stages` arrives as chat lines, so the tab collects by a short time window; it may split a long report. If it proves flaky, step 3 gains an explicit end marker (a protocol-free `GameMessage` with a sentinel, dev servers only).
- None of the steps touch saves, items, economy or the wire protocol, so no extra review beyond `studio check`.

## Out of scope (backlog)
- Tracing spans, `correlation_id` chains and the per-subsystem tick timeline (the next Trace Deck slice).
- Command families, argument suggestions, history and presets in the chat line.
- Attaching to a standalone or remote server.

## Checking
`studio check --changed` each step; `studio test` for step 1; `studio godot ui`, `world` and `jig` for steps 2 to 4; your play check of the tab at the end.

## Log
- 2026-12-15: approved. Step 1: `::inspect npc <id>` and `::inspect player <id>` (`inspect.rs`, 3 tests). Quest vars of the player are not in it yet.
- 2026-12-15: step 2: `Alt`+click (debug builds) sends `::inspect npc <id>` or `::inspect x y` (`WorldView.inspect_at`, `inspect_line` smoke-tested). Other players are not click targets, so only creatures and tiles; objects are covered by the tile line.
- 2026-12-15: step 2 widened: `::inspect item <id>`, ground items in the tile report, and `Alt`+click takes the nearest thing of any kind (creature, ground item, object by its tile, recovery cache). Other players are still not click targets.
- 2026-12-15: step 3: `link_model.gd` (Exchange, tested in `model_test.gd`), `jig_link.gd` (editor), `game_side.gd` autoload `JigLink`, a hook in `world_view.gd`, ADR 0026. The live round trip is not tested end to end yet; step 4's tab is its first user.
- 2026-12-15: step 4: `trace_deck.gd` (Now buttons and command line, Output with Copy, Captures with Replay, Last inspect) and `trace_model.gd` (tested in `model_test.gd`); `studio godot plugin` checks the tab offline, `ui-live` now sends a command through the real link and waits for its answer. No screenshot: headless Godot draws nothing. Step 5 (docs) done with this commit.
- 2026-12-15: play check: captures were listed twice (a folder reached as a backslash path and as a forward-slash one); now compared normalised, with a test. An interactive or visual replay is in the backlog.
