# **Rustbloom: The Creator & Developer Toolchain**

My central recommendation is to build Rustbloom's own **integrated development environment for game content**, rather than accumulate a collection of unrelated debug commands and editor plugins.

Think of it as a small studio toolchain built around the game itself:

- A quest author can create, inspect, simulate and test a quest without manually assembling a test character.
- A world builder can inspect terrain, collision, navigation, objects, NPCs and environmental composition in one workspace.
- A UI designer can inspect the complete interface hierarchy, theme tokens, anchors, scaling and interaction states.
- A gameplay developer can reproduce a particular world state, inspect the 600 ms simulation tick, test combat and trace a bug back to its source.
- A developer can change content, validate it, hot-reload it, run automated tests and see exactly what broke.

The important distinction is that these tools should make the *real game systems* easier to work with. We should not build a parallel quest engine, world format or UI framework just for the editors.

## **1. What Rustbloom already has**

Your roadmaps reveal a surprisingly useful foundation. This isn't a project starting from zero.

| Existing foundation                                                            | What it enables                                 |
| ------------------------------------------------------------------------------ | ----------------------------------------------- |
| TOML content pipeline, `content-check`, numeric ID lock, variable declarations | Content authoring and validation                |
| Luau through `mlua`, sandboxing, instruction budgets, suspendable dialogue     | Quest and gameplay scripting tools              |
| Generated `.d.luau` API definitions                                            | Language-server support and autocomplete        |
| Development hot reload                                                         | Rapid iteration                                 |
| Godot map scenes, exporter, piece catalogue and palette                        | Integrated world editor                         |
| 600 ms server tick and deterministic world structure                           | Reproducible simulation testing                 |
| Movable, lockable UI windows and saved layouts                                 | UI inspection and visual testing                |
| Existing commands and debug overlays                                           | A starting point for a proper developer console |
| SQLite persistence                                                             | Save-state fixtures and migration testing       |

These are directly reflected in Milestones 1 and 2. In particular, M1 already includes the first version of `content-check`, while M2 has expanded the world and added transit, quests, landmarks and the second town.&#x20;

m1-roadmap.md

m2-roadmap.md



**One current-stack detail:** Godot 4.8 became the stable release on December 10, 2026. I'd pin that version for the toolchain rather than follow development builds automatically.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://godotengine.org\&sz=32)

Godot Engine+1



## **2. Recommended architecture**

I would call the suite **Bloombench** for now.

An integrated workbench inside the Godot editor, backed by Rust tools and connected to the running game.

# **Bloombench**

PROPOSED STUDIO TOOLCHAIN

**Content Explorer**

Items, NPCs, recipes, skills, drops and references.

**Quest Lab**

Quest graphs, dialogue previews and simulation.

**Worldsmith**

World editing, collision, paths and spatial diagnostics.

**UI Atlas**

Component gallery, theme editor and layout diagnostics.

**Simulation Lab**

Combat, skills, items and repeatable scenarios.

**Trace Deck**

Tick timing, frame performance, events and entity inspection.

**Rustbloom CLI**

Shared foundation

The same validation, compilation, scenario execution and diagnostics used by Bloombench are available from the terminal and CI.

### **The most important architectural decision**

**Godot is the visual front end. Rust is the authority on content and simulation rules.**

I would preserve the current formats and assign them clear responsibilities:

| Technology | Responsibility                                                                     |
| ---------- | ---------------------------------------------------------------------------------- |
| Rust       | Game rules, content schemas, validation, simulation, testing and developer tooling |
| TOML       | Static game definitions, configuration, quest metadata and structured content      |
| Luau       | Interactive behaviour, quest sequences, dialogue flow and scripted mechanics       |
| Godot      | Visual world authoring, rendering, UI construction, editor plugins and previews    |
| SQLite     | Persistent character and world state                                               |

The system should look approximately like this:

```
                 GODOT EDITOR
                      |
                  BLOOMBENCH
                      |
          +-----------+-----------+
          |           |           |
       World       Quest        UI
       tools        tools       tools
          |           |           |
          +-----------+-----------+
                      |
              RUSTBLOOM TOOL API
                      |
          +-----------+-----------+
          |           |           |
       Content     Luau        Scenario
       compiler    tooling     runner
          |           |           |
          +-----------+-----------+
                      |
              SHARED GAME SYSTEMS
                      |
                GAME SERVER
                      |
                SQLITE / WORLD
```

The Godot plugin should use the existing map formats and exporter. It should not create a second representation of the world.

Similarly, the quest editor should not invent a separate system of quest rules that competes with the Luau runtime.

Godot supports custom editor docks through `EditorPlugin`, and custom property editors through `EditorInspectorPlugin`. These provide the right integration points without requiring a custom engine fork.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://docs.godotengine.org\&sz=32)

Godot Engine (4.8) documentation in English+1



### **2.1 The actual development toolchain**

There are several things I would adopt rather than spend time reinventing.

| Purpose                  | Recommended tool | How Rustbloom uses it                                         |
| ------------------------ | ---------------- | ------------------------------------------------------------- |
| Rust test runner         | cargo-nextest    | Fast isolated Rust test execution                             |
| Rust snapshots           | Insta            | Compare generated content, diagnostic output and map metadata |
| Property testing         | Proptest         | Find edge cases in pathfinding, inventory and simulation      |
| TOML editing             | Taplo            | Formatting, schemas, autocomplete and syntax diagnostics      |
| Luau language support    | luau-lsp         | Autocomplete, navigation, type information and diagnostics    |
| Luau validation          | `luau-analyze`   | Static type checking and linting                              |
| Luau formatting          | StyLua           | Consistent formatting of scripts                              |
| Godot UI and scene tests | GdUnit4          | Scene, node and UI testing, subject to version compatibility  |

The Rust ecosystem currently has stable Rust 1.100.1, published November 27, 2026. Godot 4.8 is the corresponding current stable engine version. Pin exact versions rather than letting CI silently follow whatever happens to be latest.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://blog.rust-lang.org\&sz=32)

Rust Blog+1



Some particularly useful details:

- `cargo-nextest` supports per-test isolation and CI-friendly execution. Use version 0.9.150 or later.&#x20;

  [image](https://www.google.com/s2/favicons?domain=https://www.nexte.st\&sz=32)

  cargo-nextest

- Insta can snapshot serialized Rust data and CLI output, making it useful for regression testing generated content.&#x20;

  [image](https://www.google.com/s2/favicons?domain=https://insta.rs\&sz=32)

  Insta Snapshots

- Proptest generates inputs and shrinks failures to smaller reproducible examples.&#x20;

  [image](https://www.google.com/s2/favicons?domain=https://proptest-rs.github.io\&sz=32)

  Proptest

- Taplo supports JSON Schema validation and a TOML language server.&#x20;

  [image](https://www.google.com/s2/favicons?domain=https://taplo.tamasfe.dev\&sz=32)

  A versatile TOML toolkit.+1

- Luau already provides `luau-analyze`; the community-maintained `luau-lsp` adds editor integration. StyLua understands Luau syntax.&#x20;

  [image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

  GitHub+2



One compatibility caveat: GdUnit4's published compatibility table currently lists Godot 4.8 development builds, but does not explicitly establish compatibility with the final 4.8 stable release. I'd test it on a separate tooling branch before making it mandatory.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



The intended result is not a complicated installation process. A developer should be able to clone the repository, run one setup command, open Godot and have the expected tools available.

## **3. Content Explorer — make content easy to create correctly**

This should be one of the first real tools.

At the moment, Rustbloom has a TOML content pipeline, numeric-ID lock file, variable declarations and `content-check`. That is precisely the foundation we need.&#x20;

m1-roadmap.md



I'd turn the existing validator into the backend of a proper content development experience.

[Editor Pro | Game Creator 2](https://images.openai.com/static-rsc-4/nykpGhXkVaTz1ebU5EslKNnOoP7Bocczi0p4hY2W_hjDKn75rgnoQ3HL0Kg1dBtcSS9DehJGSutA_Ynx5hn5rgyf472Gtq74_4skkkQMYzXtnbY8lDZ2OVhkSqoO_9rsJA8z9kQL23r5os3-m0ZeVdA4cYHtPyo0YGS7ovIeuFE?purpose=inline)

[s&box](https://images.openai.com/static-rsc-4/W-DCcNdYNsLJoyxKAXIZM2almWJV2qwrogCKjtCJLuSi6WTn-FG_sgA8df_GlMqoJCGtR09yq06t9D7pzU3SnRRHPjVK2VPrSv0mOnaNUuJygC2lNvOF1iB9BH-Zo2c-bGRl9CBwt4sSUN2CI_7SFpkziLj1YcZnsyvDEAIQNxA?purpose=inline)

[RPG Developer Bakin Editor Early Access Review - Yanfly.moe Wiki](https://images.openai.com/static-rsc-4/mCS8eEpATlmKUdSkXtuyAPYQoUJslWoar_D4dJUSdejZFBowDwnR7dYoJ3e96jbrXowDaIWpXKvHL-p3lJHJSEn5cGdGy6CFjXF9pi6k1f-x1oOdlgiD36G4JUduBcoF9qQcGIdzogFodRjA3PVqk5enIJ1VuGnNtp_xyZr_fjU?purpose=inline)

16

### **3.1 Content browser**

Create an in-editor searchable content browser.

Categories:

| Category      | Examples                                        |
| ------------- | ----------------------------------------------- |
| Items         | Salvage, weapons, ingredients, quest objects    |
| NPCs          | Mara, Yard Guard, shopkeepers, creatures        |
| Skills        | Salvaging, Fabrication, Fishing, Cooking        |
| Recipes       | Fabrication and cooking definitions             |
| Combat        | Abilities, effects, damage types                |
| Equipment     | Gear, implants, capacity requirements           |
| Drops         | NPC drop tables and rewards                     |
| Quests        | Quest definitions, prerequisites and objectives |
| World objects | Interactables, doors, stations, containers      |
| Variables     | Declared quest and world variables              |

Selecting an item should show:

- Name, description and examine text.
- ID and content file.
- Icon or 3D preview, where applicable.
- Stack size, weight and relevant stats.
- Where it is obtained.
- Which NPCs drop it.
- Which recipes consume it.
- Which quests require it.
- Which shops sell it.

This last group is particularly useful.

Imagine changing the properties of an item and immediately seeing every quest, recipe, shop and NPC affected by the change.

That's a dependency graph. It turns what is currently a manual search through a repository into a visual relationship explorer.

### **3.2 Content validation that understands the game**

Expand `content-check` into a proper semantic validator.

**Basic validation**

- Invalid TOML.
- Unknown fields.
- Missing required fields.
- Duplicate IDs.
- Invalid numeric values.
- Missing assets.
- Missing descriptions or examine text.
- Invalid skill names.

**Game-aware validation**

- Item references that do not exist.
- NPC references that do not exist.
- Recipes consuming nonexistent items.
- Quest prerequisites that cannot be satisfied.
- Quest rewards referencing nonexistent content.
- Drop tables referencing nonexistent items.
- Skill requirements referencing nonexistent skills.
- Circular recipe dependencies.
- Inaccessible interaction targets.
- Undeclared or incorrectly typed variables.
- Quest objectives with no possible completion path.

**Asset validation**

Extend the existing third-party asset checks to cover:

- License and attribution metadata.
- Missing source files.
- Missing texture or model references.
- Invalid import settings.
- Missing item icons.
- Incorrect asset dimensions or unsupported formats.

Diagnostics should be human-readable:

```
ERROR  RB-CONTENT-014

File: content/quests/rail_crossing.toml

Unknown item reference:
  signal_relay_component

Referenced by:
  rewards.item

Suggested action:
  Open Content Explorer and find the correct item ID.
```

I'd also make diagnostics clickable, so clicking an error opens the exact file and line.

The tool should support multiple output formats, including JSON for Bloombench and CI integration.

### **3.3 TOML authoring experience**

Use Taplo with schemas for each content type.

For example, opening a quest TOML file should give the author:

- Autocomplete for recognized fields.
- Documentation for properties.
- Valid enumerated values.
- Descriptions of requirements and rewards.
- Immediate schema diagnostics.

But keep one crucial distinction:

**JSON Schema validates the document structure. Rust validates the game semantics.**

A TOML schema can establish that a quest has an `id` and `rewards` field. It cannot reliably establish whether the item referenced by a reward exists in the complete Rustbloom content database.

Do not duplicate the authoritative validator in the editor.

## **4. Quest Lab — probably the highest-value creator tool**

This is where I would invest particularly heavily.

You already have Luau scripting, typed generated API definitions, suspendable dialogue scripts, hot reload and working quests.&#x20;

m1-roadmap.md



That is a good starting point for a considerably more sophisticated quest workflow.

[How to Write Branching Dialogue That Doesn't Suck](https://images.openai.com/static-rsc-4/_PohmRqnKQmrVsV3uqQeZ1VE_5SrxMKK-Nb6RfMsBqo7n3XAb8OByx0API1JydyDsfzfJBpbLqOY7DDVI5ZdGy7AYiAnA-ZAqaPV118aXXIN4QJJO1NcB5_3NNxWNchMh2zvTMRkX074FABDkkixxii26N3_pCizcRXGtzlmuCo?purpose=inline)

[Adventure Forge by Endless Adventures](https://images.openai.com/static-rsc-4/_iAAx0hXtH3uLG3Qx4O8zIgpKmR6ftWuuyWjNKa6t9x_Gsq15oYpcLAnefaqPVUiktFLpuUkbP8-FLsbHj4qpXHNlC3ydYqO9VCslIUpXZkVFr0Alg6XIcW7sHKJHoQXKYkM2yEba-LJiOd1yHxbvPsBaTNbIlBr20E36GVw7pw?purpose=inline)

[Building Wolvenkit's Quest and Scene Editor | MisterChedda](https://images.openai.com/static-rsc-4/L5eevQs-L0AiZU5LAii0aWo5OI-4uCHyM17hiUEfOqedGhi-Qb9kMmvCXcdgy-wsrnkY2NrhpNOQZgh8pZyiDJfo2qrkQOtVURzokexKVcGMCGLEAw2kR3LoHv_hcVkudpOdeNRYkPO3tH9jW8skXmOgOn8saoLzHqRn0QnCy_Y?purpose=inline)

18

### **4.1 Quest graph visualizer**

Build a visual representation of a quest's execution flow.

A quest should be understandable as something like:

```
       QUEST START
            |
     Talk to Mara
            |
       Make choice
         /     \
      Accept   Decline
        |        |
   Get relay   End
     parts
        |
   Salvaging
   level check
      /    \
    Pass   Fail
     |      |
   Repair  Explain
   signal  requirement
     |
   Return to Mara
     |
   QUEST COMPLETE
```

The editor should visualize:

- Dialogue nodes.
- Choices and their conditions.
- Item requirements.
- Inventory changes.
- Skill checks.
- Combat encounters.
- Quest stage changes.
- Success and failure paths.
- Quest rewards.
- Relevant variables.

Clicking a node opens its corresponding TOML or Luau source.

**Important design decision:** initially, generate this graph from the actual quest representation and metadata. Do not create a separate visual quest engine with duplicated rules.

A graph viewer and debugger are much cheaper to build and maintain than a full visual scripting language.

Later, support visual editing of simple, structured dialogue and objective definitions where it genuinely improves authoring.

Keep complex behaviour in Luau.

### **4.2 Quest simulator**

This is the feature I would consider essential.

A quest author should be able to create a test character with arbitrary state:

**Quest test fixture**

Proposed

Illustrative test setup, not an existing game feature.

Character level

# **18**

Salvaging level

# **15**

**Starting inventory**

Signal components

3

Scrap metal

12

**Quest state**

Level crossing

Not started

**Simulation controls**

Reset fixture

Run scenario

Conceptual interface. The actual controls should operate against an isolated test server.

More importantly, it needs to test both valid and invalid circumstances.

For every quest, support several test cases:

| Test                 | Expected result                           |
| -------------------- | ----------------------------------------- |
| Happy path           | Quest completes and rewards are delivered |
| Missing item         | Player cannot advance                     |
| Insufficient skill   | Correct requirement is communicated       |
| Wrong choice         | Correct alternative branch executes       |
| Repeated interaction | No duplicated rewards                     |
| Save and reload      | Quest progress is preserved               |
| Player disconnects   | Quest can resume safely                   |
| NPC dies or resets   | No broken quest state                     |

The simulator should show the dialogue, choices, variable changes, inventory changes and quest transitions as they happen.

### **4.3 Quest testing and debugging**

Add a timeline of executed events.

```
[001] QUEST_STARTED
[002] DIALOGUE_OPENED: mara_intro
[003] CHOICE_SELECTED: accept
[004] ITEM_ADDED: relay_component
[005] OBJECTIVE_UPDATED: collect_components
[006] SKILL_CHECK: salvaging
[007] CHECK_PASSED
[008] QUEST_STAGE_CHANGED: return_to_mara
[009] QUEST_COMPLETED
```

Clicking an event should show the responsible source script and its associated content.

Also support breakpoints or pauses at quest transitions, script invocation boundaries and dialogue choices.

The existing instruction budgets should be visible in the debugger: script execution duration, instruction consumption, errors and budget exhaustion.

### **4.4 Luau authoring standards**

I recommend a consistent scripting convention:

- All newly authored gameplay scripts begin with `--!strict`.
- Shared API definitions are generated from the Rust API, as they are today.
- Common quest behaviours become reusable typed Luau modules.
- Dialogue presentation is separated from quest progression.
- Rewards and item changes happen through authoritative server-side APIs.
- Quest progression uses named, persisted stages.
- Every important stage transition is testable.
- Scripts never assume that the player still possesses an item merely because they possessed it when a dialogue opened.

Luau's strict type-checking mode is designed specifically to surface errors during development rather than at execution time.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://luau.org\&sz=32)

Luau+1



**One particularly important hot-reload detail:** a suspended dialogue coroutine may still reference its original code. Avoid silently replacing the underlying script while it is suspended. Track script revisions and reload at safe boundaries, or explicitly restart the active test instance. This prevents a quest from running a mixture of two code versions.

## **5. Worldsmith — an actual world-building toolkit**

The current world pipeline already has authored Godot area scenes, export, derived collision, a piece catalogue and map palette. I'd build on those rather than migrate to an unrelated map editor.&#x20;

m1-roadmap.md



[Godot 4: Build an Action Combat RPG | GameDev.tv](https://images.openai.com/static-rsc-4/mFQbgOwU6LLR3Ldlw1DdcGNmqsVd_54Z4KEc5EHmMCevpIbYOrTWaG7APQDw9gOUZh-wJ_aoCd15CBT74xuehSney2etKGlN_sX6B5dghkSlZpKnFA2Ykd2_5MHUU86kjOz1-Q5LPq7LKE8PXOkOoE0sJOlv9nernrYw1pXkw_g?purpose=inline)

[Landscape Tutorial - Tutorials - Core Creator Forums](https://images.openai.com/static-rsc-4/QTWGLjIduomp2lLjePAaOh6ftHq74HwjAPR9u_oq13ZdsnRSb7Kb2LaydQquFP4bspicvzr02153UvIbga5p8cMFtOSrQ_CzSb-GoOe6xha5kAaP0ReoUAU8iWqCs1Had8a7OPCJp2gWC80cjYe1dSAGNtJtzUMmBfdNqHso-cg?purpose=inline)

[Godot 4 C# Action Adventure: Build your own 2.5D RPG | GameDev.tv](https://images.openai.com/static-rsc-4/KDU1kdo0iuP2vP7dUoaXlV2B1G-LzEpDbZBUt9nfvBdN3rZ5t0dLYbZMQ3iWJmBc3Y4z9oZeGgTddAfAvgRywY87E2A2XeO7jpNgHUTJBOySSyYy6BKsF_ntslPqI-xnlsetu2M38pyo4CoA4bu84aU4iDZOx7EvasBFNmTsiWY?purpose=inline)

18

Worldsmith should have five major parts.

### **5.1 World viewport and hierarchy**

A dedicated dock with a searchable hierarchy:

```
RUST BELT
│
├── Junction
│   ├── Terrain
│   ├── Buildings
│   ├── Props
│   ├── NPCs
│   ├── Interactables
│   ├── Spawns
│   └── Navigation
│
├── Cokeworks
│   ├── Terrain
│   ├── Buildings
│   ├── NPCs
│   └── Interactables
│
└── Pleasant Acres
    ├── Terrain
    ├── Buildings
    ├── NPCs
    ├── Stations
    └── Interactables
```

Selecting an object should expose its properties in a familiar inspector.

Useful operations include:

- Multi-select, duplicate, move, rotate and delete.
- Group placement.
- Copy/paste of object arrangements.
- Brush-based placement of props.
- Reusable environmental templates.
- Named spatial anchors.
- Undo/redo for editing operations.
- Filters for objects, collision, terrain, NPCs and interactions.

Named spatial anchors are especially useful.

Instead of teleporting to arbitrary coordinates, developers can teleport to:

- `junction.bank`
- `junction.salvage_yard`
- `cokeworks.job_board`
- `pleasant_acres.station`
- `pleasant_acres.clinic`

This also provides stable references for scenario tests.

### **5.2 Visual debugging layers**

Make all spatial information independently toggleable.

**Worldsmith overlay controls**

Proposed editor controls

**Tile and square grid**

Coordinates and boundaries.

**Collision**

Solid surfaces, walkable surfaces and blockers.

**Navigation**

Reachability and calculated paths.

**Terrain height**

Height differences, ramps and layer transitions.

**Entity IDs**

NPCs, players and placed object identifiers.

**Spawn and aggression**

Spawn regions, aggro ranges and leash boundaries.

**Interest radius**

What the server considers relevant to the player.

**World chunks**

Loaded, generated and pending regions.

**Streaming diagnostics**

Generation and loading timings.

3 overlays selected in this illustrative configuration.

This should combine your existing grid, collision, path preview, entity IDs and interest-radius overlays rather than create competing versions of them.

### **5.3 World Doctor**

This is arguably more valuable than adding another painting tool.

A button that scans the entire authored world and finds structural problems.

Example:

```
WORLD DOCTOR
-------------------------------------

JUNCTION
  ✓ Terrain bounds valid
  ✓ Collision data present
  ✓ Main paths connected
  ⚠ Northern building entrance blocked
  ✓ NPC spawn regions valid

COKEWORKS
  ✓ Terrain bounds valid
  ⚠ Yard Guard spawn overlaps solid geometry
  ✓ Tram station reachable

PLEASANT ACRES
  ✓ Bank accessible
  ✓ Clinic accessible
  ⚠ One interactable has no valid approach tile
  ✓ Tram platform connected

-------------------------------------
1 ERROR
2 WARNINGS
```

The checks should include:

| Validation               | What it prevents                           |
| ------------------------ | ------------------------------------------ |
| Connectivity             | Inaccessible areas                         |
| Spawn validation         | NPCs inside walls or unusable locations    |
| Interaction reachability | Objects that cannot be interacted with     |
| Collision validation     | Invisible walls and walkable solid objects |
| Height validation        | Invalid transitions and geometry conflicts |
| Landmark validation      | Misplaced world references                 |
| Station validation       | Broken tram routes                         |
| Chunk validation         | Missing or improperly exported world data  |
| Asset validation         | Missing pieces and resources               |

A key feature: clicking a problem should select the offending location in the world viewport.

### **5.4 Reusable world templates**

Create a library of common game-development compositions.

For Rustbloom:

- Small salvage yard.
- Fishing spot.
- Cooking station.
- Fabrication workbench.
- General store.
- Bank/credit union.
- Clinic.
- NPC conversation area.
- Enemy encounter area.
- Tram platform.
- Quest interaction area.

These are not necessarily full prefabricated scenes. They can be placement templates containing common objects, collision, markers and default properties.

A content creator should not have to remember every tiny configuration detail every time they place a familiar type of location.

### **5.5 World performance profiler**

This should directly support the current East-along-the-Line milestone.

M2 specifically requires a journey from Junction to Pleasant Acres without a frame exceeding 16.7 ms at 60 FPS, and notes that the remaining judgement must happen in an F5 play run.&#x20;

m2-roadmap.md



Worldsmith should therefore provide:

- Chunk generation time.
- Chunk loading time.
- Number of active objects.
- Collision generation cost.
- Navigation generation cost.
- Visible geometry and draw-call statistics.
- Memory usage.
- Worst client frame time.
- Server tick processing time.

The distinction between two different clocks is important:

**Client frame budget:** approximately 16.67 ms per frame at 60 FPS.

**Server simulation tick:** 600 ms between world ticks.

They should appear separately in the profiler. A 16 ms headless server operation does not prove that the rendered client has no frames exceeding 16.67 ms.

My suggested first benchmark is a repeatable Junction-to-Pleasant-Acres run, including the currently built world sections, trams and streaming. It should produce a trace and a summary rather than relying exclusively on someone's recollection of whether the journey felt smooth.

## **6. UI Atlas — build a real design system**

This is particularly relevant because M2 has most of the intended interface features built, but the interface style and rework remain open.&#x20;

m2-roadmap.md



I'd make this a priority before further styling individual windows.

[Open-Source UI Toolkit Design System for Unity 6. - Jettelly | Resources for Game Devs](https://images.openai.com/static-rsc-4/kdiM003w44vZxcfh3ANIEeNxo-k3fQcVfoX4NQb-73QI2cxb7bSuhKvhMtrj1XnngsBkXIEEgIOGBzoBYhb8Eu0-jjDXvo1PUNu_9i_Z2poZozLPEsrQJTHUCkedoJCPE0fm3ojCO6xTe-4I7rY6fNoJNbbvn4kbZ6ydPBX4Sv8?purpose=inline)

[Sci-Fi Game Set / Bundle Pack](https://images.openai.com/static-rsc-4/AwsBIeEia7m3IkT51eQUn_ivIYgYqrr8vyI_m7V4GrtiV0ihc_PWtoHftRDkbskPrUSYM6nEic8l63wSFY0m4Xek1slavcUIgnpgonfCGGhLnXEPDFIZsInCaJr7ol7QHRoP26JFXiceYXR-Y3bnVPB8sSQz4kM2ZezzB_pfqvI?purpose=inline)

[Cyberpunk Neon UI Design System GPT Image2 Prompt Example](https://images.openai.com/static-rsc-4/I97jkMPxkPnsUAvIITg5gqUW2q9O5YLkBojwO-c4l3hQQHYVp1IuyZp-mQA8kH7OwqpFW-4j6kZvLx1J8p3S_l520OMQcWMjpBGEZ6cTHl7-HfMAEGO60uol9OSD2LkfvULnLXxKCwryBY8GWg2UID40F3FlvkqJ6zUU-B8RTYM?purpose=inline)

18

The objective is to stop styling each window independently.

### **6.1 Establish UI design tokens**

Create one central theme system.

For example:

| Token                 | Purpose                          |
| --------------------- | -------------------------------- |
| `surface.base`        | Main window background           |
| `surface.raised`      | Panels and secondary surfaces    |
| `surface.interactive` | Hoverable and clickable surfaces |
| `border.primary`      | Main borders                     |
| `border.muted`        | Secondary separators             |
| `text.primary`        | Main readable text               |
| `text.secondary`      | Descriptions                     |
| `accent.primary`      | Primary interactive accent       |
| `accent.warning`      | Caution and warnings             |
| `accent.danger`       | Critical states                  |
| `state.locked`        | Unavailable choices and actions  |
| `state.selected`      | Selection state                  |

Also centralize:

- Typography sizes and font weights.
- Spacing.
- Window padding.
- Border thickness.
- Nine-slice frame styles.
- Corner treatments.
- Button heights.
- Icon sizes.
- Hover and press feedback.
- Focus indicators.

I would keep these as named Godot Theme resources and reusable visual resources.

Godot supports Theme Type Variations, which allow several styles to inherit from a common control type rather than requiring individual overrides on every button and panel. This is useful for constructing a consistent component library.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://docs.godotengine.org\&sz=32)

Godot Engine (4.8) documentation in English+1



### **6.2 Reusable component library**

Create a library of interface components.

**Rustbloom UI component catalogue**

**Window**

Header, frame, resize and lock.

**Tab group**

Selected, idle and unavailable tabs.

**Buttons**

Primary, subtle, danger and disabled.

**Item slot**

Icon, count, selection and tooltip.

**Dialogue**

Speaker, body, choices and locked states.

**Progress display**

Health, XP, adrenaline and effects.

**List row**

Skill, quest, equipment and messages.

**Tooltip**

Examine text, stats and requirements.

The objective is simple: changing the frame style of every window should be a central change, not a series of edits to individual scenes.

### **6.3 UI Gallery — the equivalent of Storybook**

This is a very useful concept from frontend development.

A UI gallery is a separate scene where every reusable component can be previewed in isolation.

For example, a button gallery displays every variant and state. An inventory gallery shows:

- Empty inventory.
- Partially filled inventory.
- Completely filled inventory.
- Selected item.
- Hovered item.
- Stacked items.
- Quest objects.
- Disabled interactions.

A dialogue gallery shows:

- Normal dialogue.
- Multiple choices.
- Disabled choices with explanations.
- Long dialogue.
- Different speaker names.
- Quest completion dialogue.

A window gallery shows:

- Normal window.
- Locked window.
- Resized window.
- Tabbed window.
- Minimized or collapsed window, where supported.
- Window with overflowing content.

This lets you polish components without navigating through the game to reach each interface state.

### **6.4 Runtime UI Inspector**

Add a developer-only UI inspector.

When you click an interface element, it should show:

```
TARGET
  InventoryWindow

NODE
  InventoryWindow/Grid/ItemSlot12

LAYOUT
  Parent: InventoryWindow/Grid
  Position: ...
  Size: ...
  Anchors: ...
  Minimum size: ...

THEME
  Resolved type: Button
  Variation: InventorySlot
  Style source: Global theme

INTERACTION
  Hovered: false
  Focused: false
  Disabled: false
  Visible: true
```

It should also provide visual layout overlays.

- Bounding rectangles.
- Anchors and offsets.
- Container allocations.
- Clipping boundaries.
- Minimum size violations.
- Focus navigation order.
- Overlapping controls.
- Content outside its parent.

This is especially helpful with movable and resizable windows.

### **6.5 Visual regression testing**

Build a set of fixed UI screenshots.

Each screenshot is associated with a defined state:

```
inventory_empty.png
inventory_full.png
equipment_selected.png
quest_journal_active.png
dialogue_locked_choice.png
bank_many_items.png
chat_long_message.png
```

When a UI component changes, run the same setup and compare the resulting screenshot with the approved reference.

The comparison should tolerate minor rendering differences where appropriate, and should be run on a controlled reference environment.

This helps catch accidental changes to fonts, spacing, clipping, scaling and positioning.

I'd also create resolution profiles for common desktop sizes and test the interface at those sizes. Add long-text stress cases even before localization is implemented.

## **7. Simulation Lab — make gameplay systems testable without playing manually**

This is the bridge between the content tools and actual gameplay.

The most important feature here is a **deterministic scenario runner**.

### **7.1 Scenario Runner**

A scenario is a repeatable set of starting conditions, actions and expected results.

For example:

```
SCENARIO: salvage_and_fabricate

CHARACTER
  Salvaging: 5
  Fabrication: 1

STARTING INVENTORY
  Scrap: 10

ACTIONS
  1. Teleport to salvage yard.
  2. Interact with salvage container.
  3. Gather scrap.
  4. Walk to fabrication station.
  5. Create a test item.

ASSERTIONS
  - Inventory has expected output.
  - Salvaging XP increased.
  - Fabrication XP increased.
  - Correct materials were consumed.
  - No duplicated rewards.
```

The scenario should run against the actual game server logic.

It should not implement a miniature alternative to the real game systems.

### **7.2 Deterministic simulation**

Rustbloom's 600 ms tick structure is an opportunity.

I would introduce a test clock that can advance simulation ticks without waiting for real-world time.

Combined with:

- Seeded random number generation.
- Known player starting states.
- Isolated SQLite databases.
- Predictable event ordering.
- Controlled save/load operations.

You get reproducible tests.

A failing test should produce the same result when run again with the same seed and inputs.

This is extremely useful when debugging combat, drop tables, NPC AI and quest progression.

### **7.3 Scenario library**

Build a library of test scenarios from actual game content.

| Scenario           | Systems exercised                                |
| ------------------ | ------------------------------------------------ |
| `new_character`    | Login, initialization, persistence               |
| `salvage_loop`     | Gathering, XP, inventory                         |
| `fabrication_loop` | Recipe requirements, material consumption        |
| `fishing_loop`     | Gathering and skill checks                       |
| `cooking_loop`     | Recipes, items and XP                            |
| `crossing_quest`   | Dialogue, choice, skill check and combat         |
| `tram_journey`     | Station discovery, transport and world streaming |
| `combat_basic`     | Abilities, damage, effects and death             |
| `recovery_cache`   | Death and inventory recovery                     |
| `implant_clamp`    | Implant charges and active/passive effects       |
| `bank_persistence` | Storage and save/load                            |
| `ui_layout_save`   | Windows, resizing, locking and persistence       |

These scenarios become regression tests.

When a developer changes inventory handling, the salvage, fabrication, bank and quest scenarios can all be executed to detect unexpected regressions.

### **7.4 Gameplay laboratories**

On top of the runner, build specialist tools.

**Combat Lab**

Configure a test encounter:

- Character skills.
- Equipment.
- Implants.
- Ability bar.
- Target NPC.
- Target stats.
- Encounter conditions.

Run the simulation and record:

- Damage per ability.
- Total damage.
- Time to defeat.
- Incoming damage.
- Adrenaline generation.
- Ability cooldown behaviour.
- Deaths.
- NPC aggression and leash behaviour.

**Loot Lab**

Select an NPC and its drop table.

Simulate many seeded kills to estimate:

- Item drop frequency.
- Rare item frequency.
- Expected loot per kill.
- Resource acquisition rates.
- Extreme outcomes.

**Progression Lab**

Compare different progression assumptions:

- How much XP does a recipe provide?
- How many successful gathers are required to reach level 20?
- Which skill becomes a bottleneck?
- How much time does a particular crafting loop take?
- Does a quest require an excessive amount of grinding?

These tools become much more important as the world grows beyond the starting area.

## **8. Trace Deck — a proper debugging and observability system**

You already have structured logging, per-tick timing, a set of admin commands and debug overlays in the M1 tooling plan. I would turn those into a central debugging experience rather than allow them to develop independently.&#x20;

m1-roadmap.md



### **8.1 Developer console**

Keep your existing `::` command system.

Improve it with:

- Command categories.
- Autocomplete.
- Argument suggestions.
- Command history.
- Help documentation.
- Named presets.
- Clear error messages.
- Permission levels.
- Command output that can be copied into a bug report.

Example command families:

| Family      | Example                          |
| ----------- | -------------------------------- |
| World       | `::tele`, `::world inspect`      |
| Items       | `::item`, `::item clear`         |
| NPCs        | `::spawn`, `::despawn`           |
| Skills      | `::setlevel`                     |
| Quests      | `::quest start`, `::quest reset` |
| Variables   | `::var`                          |
| Scripts     | `::reload`, `::script inspect`   |
| Time        | `::tick`, `::tick step`          |
| Performance | `::trace capture`                |
| UI          | `::ui inspect`, `::ui reset`     |

These are proposed command extensions, not claims about existing implementations.

One key improvement: `::reload` should validate changed content first, then atomically replace the active development content. If validation fails, keep the last known working version.

### **8.2 Entity inspector**

Click an entity in the game and inspect it.

For an NPC:

```
ENTITY: Yard Guard
ID: 1042
POSITION: ...
REGION: Rust Belt

COMBAT
  Health: ...
  Aggression: ...
  Leash: ...

AI
  Current state: ...
  Current target: ...

CONTENT
  Definition: yard_guard
  Drop table: yard_guard_drops
  Script: yard_guard.luau
```

For a player, show:

- Skills.
- XP.
- Inventory.
- Equipment.
- Implants.
- Current quest state.
- Active effects.
- Current target.
- Saved position.
- Relevant server variables.

For a tile, show:

- Coordinates.
- Piece ID.
- Height.
- Collision properties.
- Navigation properties.
- Containing world square or chunk.

### **8.3 Tick timeline**

A visual timeline of server activity is preferable to a wall of logs.

```
WORLD TICK 18452
-----------------------------------
Input processing       0.8 ms
Player updates         1.4 ms
NPC AI                 3.2 ms
Combat                  1.1 ms
Interaction             0.3 ms
Pathfinding             2.6 ms
World updates           1.7 ms
Persistence             0.9 ms
-----------------------------------
TOTAL                  12.0 ms
```

The numbers here are illustrative.

The timeline should let you expand a subsystem and inspect its individual operations.

I'd add structured identifiers to tracing events:

- Tick ID.
- Entity ID.
- Quest ID.
- Script ID and revision.
- Interaction ID.
- Region and chunk.
- Correlation ID for connected actions.

This allows you to follow something like:

`Player interacts with Mara → dialogue opens → choice selected → server invokes Luau → item granted → quest stage changed → database saved.`

One trace, rather than six separate logs.

### **8.4 Capture and reproduce**

Add a command that captures a debugging bundle.

A bundle should contain:

- Game build identifier.
- Content revision/hash.
- Player starting state.
- World position.
- RNG seed.
- Relevant command history.
- Structured log.
- Tick and frame timings.
- Scenario event timeline.
- Relevant server snapshot.
- Screenshot where applicable.

The result should be an easy-to-share file that another developer can use to reproduce the problem.

This is a major improvement to collaboration, even when there are only two or three developers.

## **9. How content creation should actually work**

One of the biggest lessons from established game-development workflows is that content should be organized around four distinct responsibilities.

| Layer        | What belongs there                  | Rustbloom example                                                |
| ------------ | ----------------------------------- | ---------------------------------------------------------------- |
| Definitions  | Static properties and configuration | NPC stats, item properties, quest metadata                       |
| Behaviour    | Conditional gameplay and actions    | Luau quest scripts, NPC behaviour                                |
| Presentation | What the player sees                | Godot scenes, icons, interface components, dialogue presentation |
| Tests        | What must work and how to prove it  | Quest scenarios, world validation, UI screenshots                |

Mixing all four into one file or one editor makes projects difficult to maintain.

### **Recommended quest-writing conventions**

I'd establish the following rules before the number of quests increases substantially.

**1. Give each quest its own identity and persistent stages.**

Use stable stage names, not fragile numeric step positions.

For example:

```
level_crossing
├── not_started
├── investigate_crossing
├── obtain_components
├── repair_signal
├── confront_threat
├── return_to_mara
└── completed
```

A stage represents a meaningful, persisted point in progression.

**2. Make dialogue and progression separate concerns.**

Dialogue presents information and choices. Quest progression determines what those choices actually do.

This makes it easier to reuse dialogue, revise text and test progression without depending on visual presentation.

**3. Make game-changing actions authoritative.**

Item grants, item consumption, XP, quest completion and rewards must be validated and executed by the server.

Never assume an action succeeded merely because the client displayed it.

**4. Make transitions safe to repeat.**

A player could disconnect, retry an interaction or send an action twice. Important quest transitions and reward delivery must not produce duplicated rewards or corrupted progression.

**5. Make the success and failure paths explicit.**

A quest should account for missing items, insufficient skills, unavailable NPCs and interrupted interactions.

**6. Give every quest at least one automated happy-path test and important negative-path tests.**

This should become a normal part of content submission, not an optional final check.

### **A sensible content organization**

I'd use logical separation similar to this, adapting it to your current repository rather than restructuring everything immediately:

```
content/
├── items/
├── npcs/
├── skills/
├── recipes/
├── drops/
├── equipment/
├── abilities/
├── implants/
└── quests/

scripts/
├── quests/
├── npcs/
├── interactions/
└── shared/

world/
├── regions/
├── objects/
├── encounters/
└── templates/

ui/
├── themes/
├── components/
├── windows/
└── icons/

tests/
├── scenarios/
├── fixtures/
├── quests/
├── combat/
├── world/
└── ui/
```

The actual file formats remain TOML, Luau and Godot scenes. This is just an organizational model.

I'd also provide templates:

`New Item`, `New NPC`, `New Recipe`, `New Quest`, `New Dialogue`, `New Encounter`, `New World Object`.

Creating something new should generate its ID, required fields, script skeleton if needed, documentation placeholders and an initial test fixture.

That way, the author doesn't have to remember every convention.

## **10. The unified development workflow**

This is what the finished system should feel like.

### **Creating a new quest**

1. **Create quest**

   Pick a quest template. The tool creates its TOML definition, Luau script and test fixture.
2. **Write behaviour**

   Use a real Luau language server with autocomplete, generated API definitions, strict type checking and formatting.
3. **Inspect the quest**

   Open Quest Lab. See the dialogue and objective graph, dependencies, stages and possible branches.
4. **Simulate**

   Select a character fixture and test the happy path, locked choices, missing items and interrupted progression.
5. **Play in the game**

   Launch a local test instance, teleport to a named location and execute the quest with the real UI.
6. **Validate and save**

   Run the content checks and automated scenarios. Commit the content and its tests together.

### **Creating a new world area**

1. Open the area in Worldsmith.
2. Place terrain, pieces, NPCs, interactables, spawn regions and navigation markers.
3. Run World Doctor and fix collision, connectivity and accessibility errors.
4. Preview the area with its debug layers and test NPC behaviour.
5. Run route and streaming benchmarks.
6. Play it in F5 and capture a performance trace.
7. Export and commit the validated world.

### **Creating or restyling a UI component**

1. Open UI Atlas and select a reusable component.
2. Edit its central theme tokens, styles and states.
3. Preview all states in the component gallery.
4. Run it inside its real game window.
5. Inspect anchors, positioning, clipping and focus behaviour.
6. Run screenshot comparisons and layout tests.

The important thing is that **the same tools support both isolated testing and real in-game validation**.

## **11. Proposed implementation roadmap**

I'd treat this as a dedicated tooling milestone, rather than scattering tool development randomly among gameplay tasks.

# **Milestone 3 — Bloombench**

Proposed direction

| Phase | Deliverable                                    | Priority |
| ----- | ---------------------------------------------- | -------- |
| 0     | Toolchain foundation and unified validation    | Critical |
| 1     | Deterministic scenario runner and trace basics | Critical |
| 2     | Content Explorer and Quest Lab                 | Critical |
| 3     | UI Atlas and design system                     | High     |
| 4     | Worldsmith and World Doctor                    | High     |
| 5     | Combat, loot and progression labs              | Medium   |
| 6     | Advanced creator conveniences                  | Later    |

### **Phase 0 — Tooling foundation**

First establish the infrastructure everything else will use.

Build:

- Pinned development tools and version verification.
- One shared Rust tooling entry point.
- Extended `content-check`.
- TOML schemas and Taplo configuration.
- Luau LSP, static analysis and formatting configuration.
- Machine-readable diagnostics.
- Godot plugin skeleton with one main Bloombench dock.
- CI integration across Windows, Linux and macOS.

A developer should be able to run something conceptually like:

```
rustbloom doctor
rustbloom check
rustbloom test
rustbloom build
```

The exact commands can preserve the existing `content-check` implementation.

**Definition of done:** A fresh checkout can verify its toolchain and validate every content file using the same rules as the editor and CI.

### **Phase 1 — Scenario runner and debugging foundation**

Build:

- Deterministic test clock.
- Seeded random number generation.
- Isolated test databases.
- Player fixture creation.
- Scriptable test actions.
- State assertions.
- Event recording.
- Reproducible simulation.
- Basic performance capture.

Use the existing salvage/fabrication loop and Level Crossing quest as the first tests.

**Definition of done:** Run the same scenario twice and obtain the same relevant gameplay state and event history.

This is the foundation that makes every later content editor more powerful.

### **Phase 2 — Content Explorer and Quest Lab**

Build:

- Searchable content database.
- Content dependency graph.
- TOML schemas and intelligent validation.
- Quest graph viewer.
- Dialogue previewer.
- Quest state inspector.
- Quest simulation fixtures.
- Automated reward and progression checks.
- Safe content hot reload.

Use Mara's errand and Level Crossing as the pilot quests.

**Definition of done:** A developer can modify an existing quest, inspect its entire progression, simulate it and identify broken branches without manually playing through the entire game.

### **Phase 3 — UI Atlas**

Build:

- Central UI theme system.
- Shared design tokens.
- Reusable window and panel components.
- Component gallery.
- Runtime UI inspector.
- Layout and anchor overlays.
- UI screenshot comparisons.
- Resolution stress tests.

This phase should start with the theme/token foundation even earlier if the M2 interface redesign is happening in parallel.

**Definition of done:** The main windows use the shared design system, and their major states can be previewed and tested independently.

### **Phase 4 — Worldsmith**

Build:

- World hierarchy.
- Improved object inspector.
- Spatial templates.
- Named world anchors.
- World Doctor.
- Collision and navigation visualizations.
- Chunk diagnostics.
- Reachability tests.
- Route performance capture.

**Definition of done:** A creator can inspect and validate a world area before manually walking around it, and performance tests can reproduce the East Line journey.

### **Phase 5 — Gameplay and balance laboratories**

Build:

- Combat encounter simulator.
- Ability comparison.
- NPC AI inspector.
- Loot distribution simulator.
- Skill progression calculator.
- Crafting and gathering efficiency reports.
- Economy analysis, as the Exchange approaches.

**Definition of done:** Gameplay balance changes can be tested quantitatively rather than relying solely on repeated manual play.

### **Phase 6 — Later conveniences**

Only after the fundamental tools are useful:

- Asset catalog with visual previews.
- More advanced NPC behaviour authoring.
- Quest templates and reusable dialogue modules.
- Automated localization checks.
- World composition templates.
- Batch content editing.
- More sophisticated UI preview and profiling.

I would not attempt to deliver every module at once. Each phase should be independently useful.

## **12. The testing strategy I would standardize**

I would introduce a proper testing pyramid. Not every change needs the full game to launch.

| Layer             | What it tests                                  | When it runs      |
| ----------------- | ---------------------------------------------- | ----------------- |
| Static checks     | TOML, Luau types, formatting, references       | Every change      |
| Rust unit tests   | Game rules and shared systems                  | Every change      |
| Property tests    | Edge cases in algorithms and state transitions | CI                |
| Content tests     | Items, recipes, NPCs and quests                | Every change      |
| Scenario tests    | Real gameplay sequences                        | CI                |
| Godot scene tests | UI components, windows and interactions        | CI                |
| Visual regression | Screenshots and layout                         | UI changes        |
| Full playthrough  | Actual gameplay and performance                | Milestone reviews |

### **Suggested CI pipeline**

```
          CODE CHANGE
               |
         FORMAT CHECKS
               |
        STATIC ANALYSIS
         /           \
    RUST CHECKS    CONTENT CHECK
         \           /
          LU AU CHECKS
               |
        SCENARIO TESTS
               |
       GODOT HEADLESS
               |
       UI / SCENE TESTS
               |
         BUILD MATRIX
       /      |       \
   WINDOWS   LINUX   MACOS
```

In practice, the pipeline should produce useful artifacts:

- Which tests passed or failed.
- Which content files are invalid.
- Which scenarios broke.
- Which screenshots changed.
- Which performance budgets were exceeded.

Use `cargo nextest` for normal Rust test execution, with `cargo test --doc` separately because nextest does not currently execute doctests.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.nexte.st\&sz=32)

cargo-nextest



Use Proptest to explore algorithmic edge cases and Insta to approve deliberate changes to generated output.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://insta.rs\&sz=32)

Insta Snapshots+1



For Godot, use headless project/import and scene smoke tests as the baseline. Add GdUnit4 after verifying compatibility with the pinned 4.8 release.

One rule I would enforce: **a bug fix should ideally come with a test that would have caught the original bug.**

## **13. Things I specifically would NOT build yet**

This is just as important as the features themselves.

**Don't build a complete visual scripting engine.** Quest graph visualization is relatively straightforward. A fully featured node-based programming language, with debugging, serialization, versioning and runtime behaviour, is a substantial separate project. Luau already gives you a capable scripting language.

**Don't build an independent world editor.** Your Godot map-authoring system already exists. Improve its usability and capabilities.

**Don't rewrite the content pipeline.** The current TOML, Rust validation and Luau combination is a sensible division of responsibilities.

**Don't build a massive bespoke desktop application.** An integrated Godot plugin and shared Rust CLI should cover the immediate needs.

**Don't add a dozen more disconnected admin commands.** Build a coherent command registry and editor interface.

**Don't make developer features accessible in production.** Administrative controls, simulation manipulation and debug endpoints should be restricted to development builds and appropriately authorized local sessions.

**Don't introduce multiplayer-specific creator tools prematurely.** Your roadmaps deliberately put multiplayer, the Exchange, crews and other regions after the current slices. The tools should make the existing single-player development more reliable without forcing those future systems into the architecture now.

# **My recommended first implementation: one vertical slice**

There is one thing I'd do before attempting the entire tool suite.

Build the first complete version around an existing Rustbloom quest: **Level Crossing**.

## **The first Bloombench vertical slice**

A small but complete creator workflow using actual game content.

1. **Content Explorer**

   Open Level Crossing and inspect its TOML definition, Luau scripts and dependencies.
2. **Quest Graph**

   See the dialogue, choices, skill check, fight, item requirements and completion path.
3. **Quest Simulator**

   Generate a test character, set skills and inventory, and run the quest.
4. **Event Timeline**

   See every quest transition, item change, dialogue event and server operation.
5. **One-click Playtest**

   Start the local server with the selected test fixture, teleport to the quest and execute it in the actual game.
6. **Automated Verification**

   Run the happy path, failure cases, save/load checks and reward duplication checks.

First vertical slice acceptance

The complete quest can be inspected, tested, debugged and playtested through the same integrated workflow.

Why this first?

Because it tests nearly every important boundary:

- Rust and Luau.
- TOML validation.
- Content references.
- Generated script APIs.
- Persistence.
- Dialogue.
- Inventory.
- Skills.
- Combat.
- UI.
- Developer commands.
- Automated testing.

Once that works, the architecture has been proven on real content. You can apply it to future quests, NPCs, regions and mechanics without guessing whether the tools will actually fit the game.

## **14. The initial implementation documents**

I'd preserve your existing working method: one approved plan per development step, then implementation and a completed plan in `done/`.&#x20;

m1-roadmap.md



My suggested new plans would be:

| Plan                       | Scope                                                     |
| -------------------------- | --------------------------------------------------------- |
| `bloombench-foundation.md` | CLI, version checks, editor plugin shell and diagnostics  |
| `scenario-test-harness.md` | Deterministic server testing and reproducible scenarios   |
| `content-explorer.md`      | Content browser, dependency graph and semantic validation |
| `quest-lab.md`             | Quest visualization, testing and debugging                |
| `ui-atlas.md`              | Theme tokens, component library and UI inspection         |
| `worldsmith.md`            | World editing and World Doctor                            |
| `simulation-lab.md`        | Combat, progression and loot analysis                     |
| `trace-deck.md`            | Runtime inspection and performance tracing                |

These should be separate plans, not one enormous implementation specification.

## **15. What the finished experience should feel like**

Imagine opening Rustbloom tomorrow, long after these tools are implemented.

You open Godot and see:

**RUSTBLOOM / BLOOMBENCH**

Development

Illustrative future dashboard

Content definitions

# **248**

Illustrative count

Quest scenarios

# **18**

Illustrative count

Validation issues

# **0**

Illustrative state

Test scenarios

# **42**

Illustrative count

**Recent checks**

Content validation passed

Passed

Luau static analysis passed

Passed

Quest scenario tests passed

Passed

Pleasant Acres UI layout review

Review

**Quick actions**

Open Worldsmith

Open Quest Lab

Open UI Atlas

Open Trace Deck

A content creator opens a quest, sees its entire progression, changes a dialogue choice, gets immediate validation, simulates it with a level-appropriate character, then launches the actual game at the quest location.

A world builder places an NPC, sees that its location is inaccessible, clicks the diagnostic, fixes the collision and reruns the test.

A UI designer changes one theme token and sees the affected windows update consistently.

A developer encounters a bug, captures its exact state and replays it.

That is the development experience I'd aim for.

## **Final recommendation**

There is no need to purchase an enormous commercial studio tool suite or attempt to recreate Unreal Editor. Godot, Rust and Luau already provide a very good foundation.

The competitive advantage for Rustbloom will come from **project-specific tools that understand the game rather than generic tools that only understand files and code.**

My priorities would be:

1. **Unified validation and developer foundation.** Build on `content-check`, the existing admin commands, Luau type definitions and Godot plugin capabilities.
2. **Deterministic testing.** Make gameplay reproducible and easy to simulate.
3. **Quest Lab and Content Explorer.** Make creating and maintaining content significantly easier.
4. **UI Atlas.** Establish the design system and make UI debugging systematic.
5. **Worldsmith.** Improve spatial authoring and automatically catch world problems.
6. **Simulation and profiling.** Make gameplay balancing and performance measurable.

I'd keep the current gameplay roadmap moving in parallel, rather than halt content production to build tools.

**The biggest investment I'd make is the shared test harness and content-validation infrastructure.** Every other tool benefits from it. Without those foundations, you could build six attractive editors and still spend most of your time discovering mistakes by manually playing the game.

With them, Rustbloom can develop into a genuinely productive little game studio environment, even with a very small team.
