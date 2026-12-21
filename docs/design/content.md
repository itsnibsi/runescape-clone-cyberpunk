# Content data

Definitions live in `content/data/**/*.toml`; numeric ids live in `content/ids.lock`. Code, scripts and maps refer to content
by key (`item.scrap_steel`). The loader is `shared::content`.

Layout: definitions are grouped in a folder per kind, in files by theme (`items/food.toml`, `npcs/acres.toml`,
`objects/climbing.toml`, `recipes/cooking.toml`; abilities and shops are still single files); engine-wide vars are in
`core/vars.toml`. Each quest has one file, `quests/<name>.toml`, holding its `[quest.*]` journal and marker tables, its
`[var.*]`, and any item only that quest uses; the script of the same name is `scripts/server/quests/<name>.luau`. Any file
may hold any kind, so this is convention, not a rule the loader checks.
Quest tables: `places` are `[x, y, level]`; list a way there from other levels after the goal. `done` lists, per ending
(var values with no step), the rewards the quest-complete card shows; the scripts grant them.

## Format
The table header gives the kind and name. Names are a lowercase letter followed by lowercase letters, digits or `_`. Files
and folders may be arranged any way (by region, by system); a key may be defined only once.

```toml
[item.scrap_steel]
name = "Scrap steel"
examine = "Bent, pitted, and still worth more than most things round here."
value = 4
weight_g = 900
tradeable = true
```

An item's `actions` are its own options, first one default; Use, Drop and Examine come with every item and are not
listed. Only Wear and Equip do anything yet, on items with a `wear` table (`docs/design/items.md`).

| Kind | Required | Optional (default) |
|---|---|---|
| `item` | name, examine | value (0, in Scrip), weight_g (0), stackable (false), tradeable (false), actions ([]), model (none), wear (none: slot, model) |
| `npc` | name, examine, model | combat_level (none), size (1), options ([]), says ([]), facing (`south`), shop (none; comes with the `Trade` option) |
| `object` | model | name and examine (both or neither; neither is scenery), category (`misc`), shape (`solid`; or `wall`), width (1), length (1), blocks_walk (true), blocks_projectiles (false), options ([]) |
| `var` | type: `int` or `bool` | default (0 / false), sync (false) |
| `varbit` | var (key of an `int` var), lsb, msb | |
| `ability` | name, description, kind (`basic`, `threshold`, `ultimate`), stat (a combat stat key), level (a hitting ability opened by `ranged` needs a gun, any other needs there not to be one) | cooldown (0, beats), hits ([]), accuracy (0), bleed, stun (0), guard, heal (0); `combat.md` |
| `recipe` | stat, level, xp, station, inputs, output | count (1; more only of what stacks), burns |
| `shop` | name | stock ([]: item and count, at most 40; tradeable, worth something, not Scrip, once each) |

- Do not list `Examine`, `Walk here` or `Cancel`: the client adds them.
- Varbits of one var must not overlap; bits are 0 to 31. A varbit starts with whatever those bits are in the var's default.
- Unknown fields are errors. All numbers are integers.
- Vars are saved with the character once a script sets them (`scripting.md`). They are not sent to the client yet, and
  scripts cannot reach varbits yet.

## Everyday commands
Run from the repository root.

| Task | Do |
|---|---|
| Check everything (CI does this) | `cargo run -p content-check` |
| Add content | write the TOML, then `cargo run -p content-check -- --write` and commit it with the lock, the script typings and the schemas (`content/schemas/`) |
| Rename a key | rename it in the TOML, then `-- --rename item.old item.new` |
| Remove a key | delete it from the TOML, then `-- --retire item.old` |

`--write` refuses to run while a locked key has no definition, so a rename done by hand cannot get a fresh id by accident.
A retired key can never be used again. `--init` creates the lock file and works only when there is none.

## The lock file
`next` holds the next free id of each kind, and live plus retired ids must be exactly `1..next`. A truncated file, a lost
line or two branches handing out the same id all fail to load. Resolving such a merge: keep the ids already on `main`, remove
the other branch's new lines and their `next` bump, then run `--write` again. Ids that only ever existed on an unmerged branch
may change; ids on `main` may not.

## Who reads it
The server loads and checks content before it listens, and refuses to start if anything is wrong. The client and the map
tools read object definitions and maps through `ContentLibrary` (see `maps.md`). The server and client use NPC and object definitions (examine, options; see `interaction.md`); items are carried and lie on the ground (`items.md`). An NPC's `model` is a scene or glTF under `client/models/` with the clips `Idle`, `Walk` and `Run` (see `characters.md`); `content-check` refuses one that does not exist. Wall objects cannot have options yet.

## Schemas for the content TOML
`content/schemas/data.schema.json` (any file under `content/data/`) and `zones.schema.json` are generated from the Rust types by
`cargo run -p content-check -- --write` and must be committed with the change (a plain check fails when stale). `studio check` validates
the real content against them with `taplo check --schema`. In an editor with Even Better TOML, associate them in the workspace
settings: `"evenBetterToml.schema.associations": {"content/data/.*\\.toml": "content/schemas/data.schema.json", "content/zones\\.toml": "content/schemas/zones.schema.json"}`
(ADR 0022). By hand: `taplo check --schema file:///<abs path>/content/schemas/data.schema.json "content/data/**/*.toml"`.

## Diagnostic codes (`content-check --json`)
Each diagnostic has `code`, `severity` (always `error` for now), `category`, `file`, `key` and `line` (each null when unknown), `message`
and `action`. A code never changes meaning; new ones go at the end. `line` is the parser's line for syntax errors, else the line of the
key's `[kind.name]` header.

| Code | Category | Meaning |
|---|---|---|
| `RB-CONTENT-001` | syntax | a data file cannot be read or is not valid TOML |
| `RB-CONTENT-002` | (unused) | reserved |
| `RB-CONTENT-003` | key | a key that is badly formed or defined twice |
| `RB-CONTENT-004` | definition | wrong shape, unknown kind, or a value that is not allowed |
| `RB-CONTENT-005` | reference | points at something missing or unsuitable (item, var, shop, station, ...) |
| `RB-CONTENT-006` | map | a map file under `content/maps/` |
| `RB-CONTENT-007` | lock | `ids.lock` unreadable, out of step with the data, or refused an edit |
| `RB-CONTENT-008` | script | a server script fails to load |
| `RB-CONTENT-009` | typings | `server.d.luau` out of date (`--write`) |
| `RB-CONTENT-010` | assets | `client/assets/third_party/` and its `THIRD_PARTY.md` disagree |
| `RB-CONTENT-011` | models | an NPC or item model or icon is missing under `client/`, or an icon is not a 64 x 64 RGBA PNG |
| `RB-CONTENT-012` | schema | `content/schemas/*.schema.json` out of date (`--write`) |
| `RB-CONTENT-013` | cycle | recipes that make an item from itself, however indirectly |
| `RB-CONTENT-014` | world | an NPC, ground item, usable object or anchor that nobody can walk to (wall-aware, on any level, following ladders and stairs) from the start or a Line station; an anchor on a blocked tile |
| `RB-WORLD-001` | climb | a ladder, hatch, manhole or staircase that lands on a blocked tile, or has no landing rule (`shared::climb`, a copy of `climbing.luau` that a server test keeps honest) |

## Review before building
The user sees the cheapest version that could still be wrong, and approves it before the expensive work starts. **One
first, then the rest**: of a batch, a kit or a set of variants, one is approved before the others are made.

| Content | Approved first | Only then | Where |
|---|---|---|---|
| Place | blueprint, then a grey walk | buildings, props | the game |
| A place's look | one street: its three technology layers, its landmark and its light | the rest of the place | the game (same camera, before and after) |
| Model or kit | grey shapes, alone and assembled | materials, variants, placing | workbench (`2`, copies, sets) |
| Character or creature | silhouette next to the player | clothes, animation | workbench (`3`) |
| Animation or effect | one loop | hooking it into gameplay | workbench |
| Quest | beats in ten lines | dialogue, scripting | chat |
| Dialogue and examines | the text | putting it in the game | chat |
| Skill or grind | the unlock ladder as a table | items, recipes, models | chat |
| UI | the state on its own | wiring it up | UI gallery |

New models start in `client/models/drafts/` and move to their real folder once approved. How the workbench works:
`docs/tech/godot-tools.md` > Workbench. How a model is made and what to check: `models.md`.

## Free fields (`data`)
Items, NPCs, objects and stats may carry a `[<key>.data]` table of whole numbers, flags, text, lists and tables (no fractions: write ratios in parts per hundred). The engine ignores it; scripts read it with `def(key).field` (`design/scripting.md`). `key` and `name` are taken. Engine fields stay typed and misspellings of them still fail; only `data` is open. Stats and containers are declared in `data/core/stats.toml` and `containers.toml`.
