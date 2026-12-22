# Add an item

## Edit
- `content/data/items/<theme>.toml` (`food`, `gear`, `materials`, `parts`, `tools`, `misc`).
- `client/icons/<name>.png`, if the item has a `model` (below).

## Example (from `items/food.toml`)
```toml
[item.ration_bar]
model = "neon/items/ration_bar.glb"
name = "Ration bar"
examine = "Best before a date nobody can read."
value = 5
weight_g = 90
tradeable = true
heal = 20
actions = ["Eat"]
```
Only `name` and `examine` are required. Also: `stackable`, `value` (Scrip).

## The kinds that do something
- **Material or tool:** no `actions`. Use, Drop and Examine come for free; do not list them.
- **Food:** `heal` above 0 and exactly `actions = ["Eat"]`.
- **Worn:** `actions = ["Wear"]` or `["Equip"]`, plus `wear` and optionally `gear`:
  ```toml
  wear = { slot = "main_hand", model = "neon/items/worn_pry_bar.tscn" }
  gear = { accuracy = 2, damage = 6, speed = 4 }
  ```
  Slots are listed in `data/core/containers.toml`. `head`, `main_hand`, `off_hand` and `back` need a `wear.model`.
  A main-hand item with `gear` needs a `speed` (in beats); only it may have `speed` or `range` (a gun). Ammo stacks.
- **Charge cell:** `actions = ["Charge"]` and `charge = 1..100`.

Any other option (say "Read") is refused: a new kind of item action **needs Rust**.

## Model and icon
The quickest way: point `model` at an existing model in `client/models/neon/items/`. The icon is named after the **key**, so a
new key still needs `client/icons/<name>.png`:
```
& $env:GODOT --path client -s res://tools/render_item_icons.gd     # opens a window, renders every item
& $env:GODOT --headless --path client --import
```
Check `git status` afterwards: it re-renders all icons. A new shape is a function in `tools/blender/neon/items.py`
(`docs/design/neon-kit.md`). Without a `model` the check passes, but the item has no picture in the pack.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
```
In game (restart first): `::item ration_bar`.

## How players get it
A drop ([npc.md](npc.md)), a gather ([gathering.md](gathering.md)), a recipe ([recipe.md](recipe.md)), a shop
([shop.md](shop.md)), a quest reward ([quest.md](quest.md)), or lying on the ground (`[[item]]` in a map).

## Traps
- `--write` is needed before anything can load the new key.
- A shop will not stock an item that is not `tradeable`, or has `value = 0`.
