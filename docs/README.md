# Docs map

New here: the root `README.md` says how to run and check the game, `guides/README.md` how to add to it.

Read `STATUS.md` first, then only the one file below that answers your question. Find code through
`tech/system-map.md` (one line per system: what, where, which doc) rather than by browsing. For a big file, grep its
headings and read only that section. Finished plans are deleted; git history is the archive.

| File | Answers | Read when |
|---|---|---|
| `guides/README.md` | How to do common jobs, hosting a server included (`guides/host.md`) | adding or changing something |
| `vision.md` | What the game is meant to be | judging whether something belongs |
| `STATUS.md` | Where we are, what's next, what waits for the user | every session, first |
| `tech/rework-audit.md` | The rework: what is engine, script, frozen or deleted | any structural change |
| `strategy.md` | Why the foundation reset (older; the rework plan supersedes its roadmap) | before reopening a direction |
| `playtest.md` | Everything that waits on the user's eyes, in play order, with defaults | before asking for a playtest; after one |
| `backlog.md` | Parked work, by area | something is out of scope; parking an idea |
| `decision-log.md` | Calls made while the user was away, for their review | reviewing autonomous work; making such a call |
| **tech/** | | |
| `tech/system-map.md` | Every system: what it does, its code, its doc | finding code; adding a system |
| `tech/workflow.md` | WIP limit, commit per step, playtest pack, decisions, parallel sessions, art loop | starting a feature; ending a session |
| `tech/commands.md` | The commands you use daily | running, testing, checking |
| `tech/godot-tools.md` | Playing, dev commands, places, screenshots, workbench, Godot runs | playing, screenshots, item art |
| `tech/android.md` | How the Android demo package is built and what differs in it | building or changing the phone demo |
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
| `design/ui-format.md` | Windows and themes as data (being built: ADR 0033) | the interface plan |
| `design/ui-editor.md` | The interface editor (`F7`): keys, screen, rules, code | changing a window or the look, or the editor |
| `design/map-editor.md` / `data-editor.md` | The map editor (`F4`) and the data editor (`F6`): keys, screen, rules, code | changing the world, a definition or the editors |
| `design/interaction.md` | Hover, click, menus, walking to things | input and cursor behaviour |
| `design/items.md` / `economy.md` | Inventory, equipment, bank, shops; sinks and sources | item or price changes |
| `design/skills.md` / `progression-ladders.md` / `grind.md` / `combat.md` | Skills, XP, recipes; combat maths | gameplay numbers |
| `design/content.md` / `scripting.md` | Content TOML, keys, ids; Luau API and sandbox | content or scripts |
| `design/maps.md` / `pathfinding.md` | Areas, export, squares; collision and paths | world building |
| `design/persistence.md` | Saves, migrations, audit | anything stored |
| `design/models.md` | How a model is made and reviewed, grey to approved | a new model or variant |
| `design/assets.md` / `characters.md` | Art look, pipeline, licences; character kit | art and models |
| `design/art-wishlist.md` | Items and things still drawn with a stand-in | picking what to model next |
| **world/** (lore; tone and names are the user's call) | | |
| `world/world.md` | Tone, look, the short version | any text, quest or area |
| `world/trailer.md` | The first trailer: its story, its shots, how to make it again | changing or re-making the trailer |
| `world/tower/pitch.md` / `content.md` | **The Dead Tower, what is being built now**: hook, core loop, first 30 minutes; its draft content | work on the tower, Footing or their quests |
| `world/brakemans-cross.md` | The first town: plan, people, tone | work in or on the Cross |
| `design/neon-kit.md` | How a kit model is made, its materials, light and budget | any new model |
| `world/art-direction.md` | How the world should look: premise, three tech layers, palette, lighting, factions, regions | any art, model, area or UI look decision |
| `world/countryside.md` | What each place outside the City is for: focal point, path, edges | work on a map square in the country |
| `world/cokeworks.md` | The Cokeworks: what it is for, shifts, its areas, what must not move | work in or on the Cokeworks |
| `world/city-streets.md` | The plan for the City's streets (on paper, not built) | dressing or building in the City |
| **plans/** | | |
| `plans/YYYY-MM-DD-*.md` | One feature: status in frontmatter (`studio plans` lists them) | working on that feature |
