# Add a skill

**A gathering or making skill is data only. A combat skill needs Rust.**

## Edit
- `content/data/core/stats.toml`: the skill.
- At least one thing that uses it: [gathering.md](gathering.md) or [recipe.md](recipe.md).
- Optional client polish (GDScript): a picture in `client/scripts/ui/skill_icon.gd` and a sentence in `ABOUT` in
  `client/scripts/ui/skills_panel.gd`, both matched by the skill's name. Without them the icon is blank.

## Examples (the shape used by the acceptance test, `server/src/world/acceptance_tests.rs`)
```toml
[stat.test_foraging]
name = "Test foraging"
order = 9
group = "gathering"
data = { turn_beats = 2, gather = "Forage", start = "You start foraging.", got = "You pick {a_item}." }

[stat.test_brewing]
name = "Test brewing"
order = 10
group = "making"
data = { turn_beats = 5, make = "Brew", start = "You start brewing.", got = "You brew {a_item}." }
```
| Field | Meaning |
|---|---|
| `order` | the skill's number; take the next free one (9 today) |
| `turn_beats` | beats per attempt |
| `gather` or `make` | the menu option things and stations must offer |
| `start`, `got` | chat lines; `{item}` / `{a_item}` become the item's name |
| `verb`, `counted` | for the level-up line "you can now <verb> ..." |
| `burnt`, `moved` | lines for a burn, or a spot that moves away |

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
```
In game: `::setlevel test_foraging 10`.

## Traps
- **Never change or reuse an existing `order`.** XP is saved by that number.
- The first nine are named in Rust (`shared/src/stats.rs`); they must stay at 0..8.
- Some tests expect exactly nine skills and will need updating: `shared/src/stats.rs` (run `cargo test -p shared`) and
  `GOLD_XP` in `server/src/world/combat_golden_tests.rs`.
- A new recipe skill also trips the recipe test in `server/src/world/scene.rs` (see [recipe.md](recipe.md)).
- Combat (`group = "combat"`) trains through `scripts/server/combat/xp.luau`, but the engine's combat levels and
  combat styles only know the existing skills.
