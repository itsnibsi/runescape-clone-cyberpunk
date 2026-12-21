# Add a recipe

Data only: `scripts/server/skills/make.luau` runs every recipe.

## Edit
- `content/data/recipes/cooking.toml` or `fabrication.toml`.
- The input and output items, if new ([item.md](item.md)).

## Examples
```toml
[recipe.cooked_eel.data]
stat = "stat.cooking"
level = 5
xp = 22
station = "object.cookfire"
inputs = { "item.raw_eel" = 1 }
output = "item.cooked_eel"
burns = { item = "item.burnt_fish", chance = 40, stops = 15 }

[recipe.nails.data]
stat = "stat.fabrication"
level = 1
xp = 10
station = "object.workbench"
inputs = { "item.scrap_steel" = 1 }
output = "item.nails"
count = 15
```
Note the header ends in `.data`. `count` above 1 only if the output is `stackable`. `burns`: `chance` percent at the
recipe's level, falling to 0 at level `stops` (which must be higher).

## Stations
`station` is an object whose `options` contain the skill's `make` word: `Cook` or `Fabricate`. A new station is only data:
an `[object.*]` with that option, placed on a map. It opens the Make window with every recipe for it.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
cargo run -q -p studio -- sim progression cooking --from 1 --to 30
```
In game: `::item raw_eel 5`, `::setlevel cooking 5`, then click the station.

## Traps
- Recipes may not loop (A made from B made from A).
- `server/src/world/scene.rs` pins the **set of recipe levels**. Allowed today:
  Fabrication 1 3 5 10 12 15 20 25 30 40 50 55 60 70 80 90 99;
  Cooking 1 5 10 15 20 25 30 40 45 50 60 65 70 80 85 90 99.
  Another level means updating that list. So does a new recipe at Fabrication 5 or Cooking 15.
- The same test allows `burns` only on Cooking, and wants every station placed in the world.
- If every input is sold in a shop, making and selling must not make money
  (`nothing_made_from_shop_stock_sells_for_more_than_the_stock_cost`): shops charge `value`, pay half.
