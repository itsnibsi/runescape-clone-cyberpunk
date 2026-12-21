# Rework audit: what stays engine, what becomes script, what goes

Step 1 of `plans/2026-12-21-rework.md`. Line counts are from 2026-12-21 (non-test unless said). The call is mine; the
user overrules by editing a row. Test for the **engine**: it must not know the words combat, bank, shop, quest, skill, tram
or implant. Test for **content**: a new instance ships as TOML + Luau with no Rust change.

Fates: **E** engine, keep. **S** rule, becomes TOML + Luau (the Rust goes once the script runs it). **K** keep as is
for now. **F** freeze (stays in the tree, off the critical path, no new work). **X** delete.

## Shared crate (8.6k)
| Module | Lines | Fate | Note |
|---|---|---|---|
| `coords`, `constants`, `numeric`, `names`, `markup`, `zones`, `anchors` | ~740 | E | constants trimmed to engine ones |
| `collision`, `pathfinding`, `reach`, `climb` | 1370 | E | movement and reach are engine |
| `map` | 1423 | E | gains the writer (editor step 3) |
| `protocol/*` | 1620 | E | thinned: intents become generic (`Interact`, `Move`, `Choose`, `Edit*`), no per-system messages |
| `content/{load,defs,ids,schema}` | 1950 | E | the loader is generalised: defs are open tables with typed engine fields, extra fields free for scripts |
| `inventory` | 340 | E | a container with slots; bank, equipment and shops become containers by config |
| `combat`, `xp`, `skills`, `equipment`, `implant`, `shop`, `chat`, `commands` | ~1000 | S | formulas move to Luau; `chat` and `commands` stay if generic |

## Server (30k, of which 11k tests)
| Area | Lines | Fate | Note |
|---|---|---|---|
| `tick`, `net`, `online`, `persist/*`, `cli`, `main`, `repro`, `harness`, `scenario` | ~5400 | E | the loop, wire, saves, replay and scenario harness |
| `script/*` | 1710 | E | the Luau host; reshaped by step 2 (events, verbs, suspension) |
| `world/mod`, `player`, `npc`, `interaction`, `scene`, `interest`, `timers`, `vars`, `clock`, `spawn`, `arrival`, `dialogue`, `items`, `devtools` | ~6000 | E | split and slimmed; `mod.rs` (2.4k) is the first thing to break up |
| `world/combat`, `abilities`, `cache` (death), `implants` | 1880 | S | the first rules to move: combat as a script on `hp` verbs, abilities as defs |
| `world/skills/*` (gather, make, work) | 720 | S | gathering and making as def tables plus one script per verb |
| `world/bank`, `shop`, `equipment` | 840 | S | containers plus scripts |
| `world/ride` (trams) | 285 | S | a script on movement verbs |
| `world/inspect`, `devplay`, `crowd`, `bin/bench_*`, `loadtest` | ~1650 | F | dev and measurement; keep working, no new work |
| Tests for rows marked S (`combat_tests`, `ability_tests`, `bank_tests`, `shop_tests`, ...) | ~6k | X when the script replaces the Rust | each becomes a scenario test of the script |

## Client (25k GDScript, 3.9k Rust extension)
| Area | Lines | Fate | Note |
|---|---|---|---|
| `world_view`, `map_view`, `entity_view`, `character`, `models`, `surfaces`, `camera_*`, `cursors`, `interaction`, `minimap*`, `sky/horizon/water` | ~7000 | K | the renderer and input; the base for editor mode |
| `ui/window_manager`, `ui_window`, `layout`, `ui_theme`, `keybinds`, widgets | ~2100 | K | the base of the UI editor |
| Per-system panels (`bank`, `shop`, `skills`, `ability_*`, `make`, `equipment`, `implants`, `journal`, `quest_*`, `tracker`, `combat_hud`, ...) | ~5000 | S | replaced by data-described windows (UI editor), then deleted |
| `*_smoke`, `gallery/*`, `ui_smoke` (4.6k), `dev_*` | ~7500 | F | trimmed to a few smokes that cover the engine |
| `district/*`, `tram_*`, `departure_*`, `intro_cinema`, `route_profile`, `workbench/*` | ~2600 | F | city life and set pieces: out of the way until the engine stands |
| `client-ext` | 3874 | E | thinned along with the protocol |
| `addons/jig` (explorer, quest lab, trace, ui atlas) | ~3000 | K | bases of the data editor; `ui_atlas` goes with the UI editor |

## Tools, art, docs
| Area | Fate | Note |
|---|---|---|
| `tools/studio`, `tools/content-check` | E | the gate and the content validator; `content-check` follows the loader change |
| `tools/sim` (1.3k balance labs) | F | combat now asks the scripts for its formulas (`ScriptHost::formula`); the other labs still read defs |
| `tools/blender`, `client/models` (112 MB), `client/tools/make_*_models` | F | art stays as data; no new kits |
| `tools/world/*.py` (3.8k) | X | city and axis generators; the world is edited by hand now. Deleted in step 3 unless a step names one |
| `docs/world/**`, `docs/plans/2026-12-20-*`, `phase-b-*` | X in step 3 | worldbuilding, art direction and the street plan; `world.md`, `art-direction.md` kept as one short page each |
| `docs/design/*` | rewrite | each file is replaced by the matching script and def when its system moves |
| Plans in `playtest` or `in-progress` that touch removed systems | X in step 3 | settings, death, auto-abilities, departure notice, render modes, intro shots, and so on |

## Content (kept as data)
86 items, 80 NPCs, 571 objects, 43 recipes, 3 quests, 11 abilities, 8 shops, 156 map squares, 12 Luau scripts. These
carry over as TOML. Fields the engine does not know (a weapon's `attack`, a recipe's `inputs`) become free-form def fields
read by scripts.

## Order of work
1. Step 2 spec fixes the verbs. 2. Break up `world/mod.rs`. 3. Move combat first (smallest, most tested), then gathering,
then bank, shop, equipment. 4. After each move the old Rust and its tests are deleted in the same commit. 5. Panels follow
once the UI format exists. Everything marked F is left alone until the slice stands.
