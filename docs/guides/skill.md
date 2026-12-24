# Add a skill

**A gathering or making skill is data only. A combat skill needs Rust.**

## Edit
- `content/data/core/stats.toml`: the skill.
- At least one thing that uses it: [gathering.md](gathering.md) or [recipe.md](recipe.md).
- No client code: its `about` and `icon` say how the skills window shows it, and its `gather` or `make` option gets
  the work pointer. Only a new picture is GDScript (`client/scripts/ui/skill_icon.gd`: a name in `DRAWN` and its drawing).

## Examples (the shape used by the acceptance test, `server/src/world/acceptance_tests.rs`)
```toml
[stat.test_foraging]
name = "Test foraging"
order = 200
group = "gathering"
data = { turn_beats = 2, gather = "Forage", start = "You start foraging.", got = "You pick {a_item}.", about = "Pick what grows." }

[stat.test_brewing]
name = "Test brewing"
order = 201
group = "making"
data = { turn_beats = 5, make = "Brew", start = "You start brewing.", got = "You brew {a_item}." }
```
| Field | Meaning |
|---|---|
| `order` | the skill's number; take the next free one (11 today) |
| `turn_beats` | beats per attempt |
| `gather` or `make` | the menu option things and stations must offer |
| `start`, `got` | chat lines; `{item}` / `{a_item}` become the item's name |
| `about` | what hovering the skill says |
| `icon` | a picture's name in `skill_icon.gd` `DRAWN`; left out, a plain diamond |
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
- The index test in `tools/content-check/src/index.rs` writes its own `ids.lock`: give it the new skill's id. The recorded runs leave out skills
  added since (`RECORDED_SKILLS` in `work_golden_tests.rs`).
- A new recipe skill also trips the recipe test in `server/src/world/scene.rs` (see [recipe.md](recipe.md)).
- Combat (`group = "combat"`) trains through `scripts/server/combat/xp.luau`, but the engine's combat levels and
  combat styles only know the existing skills.
