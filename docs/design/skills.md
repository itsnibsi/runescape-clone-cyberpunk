# Skills

Plan: `docs/plans/2026-12-08-skills.md`. Code: `shared::skills`, `shared::xp`, `server/src/world/skills/` (`mod.rs` XP
and levels, `work.rs` what a character is busy at, one module per skill), `client/scripts/ui/skills_panel.gd`,
`xp_drops.gd`, `ui/make_panel.gd`.

Four skills so far: Salvaging, Fabrication, Fishing and Cooking, levels 1 to 99 on the classic curve.

## Who supplies whom
| Skill | Needs | Gives | Supplies |
|---|---|---|---|
| Salvaging | pry bar | scrap steel, copper wire, spring steel | Fabrication |
| Fishing | hand line; eel trap for eels | raw canal fish, eel, mudcarp | Cooking |
| Fabrication | the metals | shiv, eel trap, welding mask | Fishing (the trap), combat later |
| Cooking | raw fish | cooked fish | healing, with combat |

## Gathering
- Click a source: walk up to it, then a turn every 4 beats (2.4 s), each with a chance of one item and its XP, until the
  inventory is full or something else is asked for. Sources do not run out.
- The level, the tool (carried or worn) and room are checked at the start and at every turn.
- Asking for what is already being done changes nothing.
- The chance rises from the first figure at the required level to the second 20 levels above it.

| Source | Level | XP | Chance % | Tool |
|---|---|---|---|---|
| Slag heap | 1 | 15 | 50-90 | pry bar |
| Cable spool | 5 | 20 | 45-85 | pry bar |
| Derailed wagon (north of the line, east of the platform) | 15 | 35 | 40-80 | pry bar |
| Fishing spot | 1 | 15 | 50-90 | hand line |
| Eel run | 5 | 22 | 45-85 | eel trap |
| Deep water (west along the canal) | 15 | 40 | 35-75 | hand line |

The pry bar and hand line lie where they are used and Bel sells both. The eel trap cannot be bought, only made.

## Making
- Click the workbench (`Fabricate`) or the cookfire (`Cook`), or use an ingredient on it, for the make window: a line per
  recipe with what it takes, dimmed until the level and ingredients are there.
- A click on a line makes 1, 5, 10 or All, one per turn: 4 beats at the bench, 3 over the fire. Right click offers every
  amount and a typed one.
- A turn takes the ingredients and gives the result together or not at all, and saves at once (`craft` audit lines).
- It stops when the amount is done or something is missing, or when something else is asked for. Clicking the station
  again stops it and reopens the window.
- Cooking can burn: 40% at the recipe's level, falling evenly to nothing at the level in the table. A burnt fish gives no
  XP.

| Recipe | Takes | Level | XP | Burns until |
|---|---|---|---|---|
| Shiv | 1 scrap steel | 1 | 15 | |
| Eel trap | 1 scrap steel, 3 copper wire | 5 | 75 | |
| Welding mask | 2 spring steel, 2 copper wire | 15 | 110 | |
| Canal fish | 1 raw canal fish | 1 | 15 | 11 |
| Eel | 1 raw eel | 5 | 22 | 15 |
| Mudcarp | 1 raw mudcarp | 15 | 40 | 25 |

Recipes are `[recipe.*]` tables in `content/data/recipes.toml`; `content-check` checks their items, station and levels.

## Adding a source
Give an object, or an NPC that stands in the water (`in_water`), the skill's option (`Salvage` or `Fish`) and a
`gather` table:

```toml
gather = { skill = "salvaging", level = 5, xp = 20, item = "item.copper_wire", tool = "item.pry_bar", chance = [45, 85] }
```

Place it in the area scene (`docs/design/maps.md`). Fishing spots are NPCs, not objects, so that they can move later.

## Seeing it
The Skills window gives each skill a card: level/maximum, the XP to the next level and a thin bar through the current one
(red at its start, green near the next). The total has its own card; hovering a skill gives its XP. XP gains rise
beside the minimap, a level-up is a line in Messages naming what it opened, and a working character plays `Interact`.

## Dev command
`::setlevel <skill> <level>`, e.g. `::setlevel fishing 15`.
