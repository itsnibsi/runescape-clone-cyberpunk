# Docs map

Read `STATUS.md` first, then only the one file below that answers your question. Find code through
`tech/system-map.md` (one line per system: what, where, which doc) rather than by browsing. Big files have a
section index at the top: read that section, not the whole file. `plans/done/` and `archive/` are history: don't
read them unless asked.

| File | Answers | Read when |
|---|---|---|
| `STATUS.md` | Where we are, what's next, what waits for the user | every session, first |
| `strategy.md` | Why the foundation reset, the decisions D1 to D8, the roadmap with kill criteria | before reopening a direction; planning a phase |
| `playtest.md` | Everything that waits on the user's eyes, in play order, with defaults | before asking for a playtest; after one |
| `backlog.md` | Parked work, by area | something is out of scope; parking an idea |
| `decision-log.md` | Calls made while the user was away, for their review | reviewing autonomous work; making such a call |
| **tech/** | | |
| `tech/system-map.md` | Every system: what it does, its code, its doc | finding code; adding a system |
| `tech/workflow.md` | WIP limit, commit per step, playtest pack, decisions, parallel sessions, art loop | starting a feature; ending a session |
| `playtest.md` | The current playtest checklist and open decisions (written by `/playtest`) | the user is about to play |
| `tech/commands.md` | The commands you use daily | running, testing, checking |
| `tech/godot-tools.md` | Raw Godot runs, screenshots, map export, art pipeline | screenshots, exporting maps, item art |
| `tech/quality.md` | The code bar: lints, tests, review, what CI runs | writing or reviewing code |
| `tech/cast-audit.md` | Every numeric cast site and its verdict; the five lints and the helpers in `shared::numeric` | adding a cast; changing item, XP, money or coordinate maths |
| `tech/performance.md` | Tick benchmark (`bench_tick`), numbers before and after, scale ceiling, risks | touching anything per-tick; adding load |
| `tech/tick-order.md` | The fixed order of one server tick | touching `World::tick` or timing |
| `tech/protocol.md` | Wire messages and framing | changing `shared/src/protocol/` |
| `tech/versions.md` | Pinned toolchain and crate versions | adding or upgrading a dependency |
| `tech/decisions/` | Why things are the way they are (ADRs, numbered) | before reopening a decision |
| **design/** (one per system) | | |
| `design/interface.md` | Windows, panels, theme, gallery | client UI work |
| `design/ui-elements.md` | Element kinds and their states | a new panel or widget |
| `design/interaction.md` | Hover, click, menus, walking to things | input and cursor behaviour |
| `design/items.md` / `economy.md` | Inventory, equipment, bank, shops; sinks and sources | item or price changes |
| `world/blueprints/how-to.md` | How a place is planned, grey-boxed, compared and built, with the subagent prompts | building or rebuilding a place |
| `design/skills.md` / `progression-ladders.md` / `grind.md` / `combat.md` | Skills, XP, recipes; combat maths | gameplay numbers |
| `design/content.md` / `scripting.md` | Content TOML, keys, ids; Luau API and sandbox | content or scripts |
| `design/maps.md` / `pathfinding.md` | Areas, export, squares; collision and paths | world building |
| `design/persistence.md` | Saves, migrations, audit | anything stored |
| `design/models.md` | How a model is made and reviewed, grey to approved | a new model or variant |
| `design/assets.md` / `characters.md` | Art look, pipeline, licences; character kit | art and models |
| **world/** (lore; tone and names are the user's call) | | |
| `world/world.md` | Tone, look, the short version | any text, quest or area |
| `world/art-direction.md` | How the world should look: premise, three tech layers, palette, lighting, factions, regions | any art, model, area or UI look decision |
| `world/art-direction-references.md` | The Phase 1 reference sheet: what to take from each touchstone, and what not to | reviewing the art direction |
| `world/world-map.md` / `world-plan.md` | The whole map; how we build it | a new region |
| `world/junction.md`, `regions/<name>.md` | One place in detail | working in that place |
| `world/megacity.md` | The City district prototype on the workbench, and the street rules it is checked against | city layout, street design, `tools/world/megacity.py` |
| `world/market-town.md`, `review-2026-12-16.md` | The next town's look test; the game measured against the vision | the market town milestone |
| `world/factions.md` / `travel.md` | Factions; the Line and travel | quests, dialogue, travel |
| **plans/** | | |
| `plans/done/m3-jig.md` | Milestone 3 (Jig), closed | what the dev tools cover |
| `plans/YYYY-MM-DD-*.md` | One feature: status in frontmatter (`studio plans` lists them) | working on that feature |
