# Jig 2a: Scripts layout, semantic validation, and Content Explorer

Status: **built 2026-12-14, waiting for the user to try it in play.** Differences from the text below: the layout went further (themed files per kind), `New Quest` has no `Quest.bind` yet (that is the Quest Lab plan), and the index is `content-check --index` / `studio content-index`. Part of [m3-jig.md](m3-jig.md) (Priority 0 — Critical). Depends on `2026-12-14-jig-plugin-shell.md`.
Goal: clean up `content/scripts/server/` organization by category, upgrade `content-check` into a game-aware semantic validator, and build the Jig Content Explorer dock.

## Scope
- **Category-first `content/scripts/server/` & co-located `content/data/` layout:**
  - Reorganize scripts from mixed location buckets (`cul_de_sacs/`, `common/`, `junction/`, `cokeworks/`) into functional categories: `quests/` (`crossing.luau`, `mara_errand.luau`, `model_home.luau`, `foreman_odum.luau`), `npcs/` (`lask.luau`, etc.), `objects/` (`climbing.luau`, `street_tech.luau`), `skills/` (`fishing_spots.luau`), and `shared/` (reusable typed helper modules).
  - Co-locate per-quest data (`[quest.<k>]`, any extra quest `[var.*]`/`[varbit.*]`, quest-only `[item.*]`) into `content/data/quests/<name>.toml` (using `load_defs`'s existing recursive TOML merge), keeping `content/data/core/vars.toml` for engine globals (`combat_style`, `playtime`) and leaving `client/` paths unchanged.
  - Add sandboxed `require("shared/...")` support in `server::script` (cycle-checked, read-only module table) so shared Luau helpers stay DRY.
- **Game-aware semantic & asset validation (`content-check` / `studio check`):**
  - Validate cross-references everywhere: items in recipes/shops/drops/quest steps/done rewards, NPCs in spawns/scripts, skills in recipes/gathers/abilities, circular recipe dependencies, and missing descriptions/examine text.
  - Validate asset integrity: `THIRD_PARTY.md` coverage, missing icons/models, and icon/texture dimensions/formats.
  - Emit structured index JSON (`studio content-index --json`) containing definitions, locations, and reverse dependencies.
- **Content Explorer tab in Jig (`client/addons/jig/`):**
  - Searchable browser across all categories (Items, NPCs, Skills, Recipes, Combat, Equipment, Drops, Quests, World Objects, Variables).
  - Detail inspector showing properties, icon/3D preview link, file/ID, and **reverse dependency graph** (where obtained, which NPCs drop it, which recipes consume it, which quests/shops reference it).
  - Content creation templates (`New Item`, `New NPC`, `New Recipe`, `New Quest`, `New World Object`): `New Quest` generates a self-contained 2-file bundle (`content/data/quests/<name>.toml` + `content/scripts/server/quests/<name>.luau` using `Quest.bind` and a stage-handler table), assigns IDs (`content-check --write`), and adds a starter scenario fixture.

## Tests and checking
- `server::script` tests verifying sandboxed `require("shared/...")` (valid load, cycle rejection, no filesystem escape).
- `content-check` unit tests for each new semantic/asset error code (`RB-CONTENT-*`) and `insta` snapshot of the content dependency graph JSON.
- `studio check` and `luau-lsp` pass after moving scripts to the category layout.
