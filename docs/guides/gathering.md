# Add a gathering resource

A thing you click again and again for items and XP. Data only: `scripts/server/skills/gather.luau` runs all of them.

## Edit
- The thing: `content/data/objects/<area>.toml` (salvage) or `content/data/npcs/fishing_tiers.toml` (fishing spot).
- The item it gives: see [item.md](item.md).
- A map file ([README](README.md#placing-it-in-the-world)).

## Example: an object (from `objects/junction.toml`)
```toml
[object.slag_heap]
model = "town/scrap_heap.tscn"
category = "salvage"
name = "Slag heap"
examine = "Everything the junction gave up on, in one pile."
width = 2
length = 2
blocks_projectiles = true
options = ["Salvage"]
data.gather = { stat = "stat.salvaging", level = 1, xp = 15, item = "item.scrap_steel", tool = "item.pry_bar", chance = [65, 92] }
```
| Field | Meaning |
|---|---|
| `stat` | a skill with a `gather` word in `data/core/stats.toml` |
| `level`, `xp` | level needed; XP per item (at least 1) |
| `item` | what you get |
| `tool` | optional; must be carried or worn |
| `chance` | percent per turn at `level` and 20 levels above (1..100, not falling) |
| `runs_dry` | optional `{ one_in, beats }`: each item has one chance in `one_in` of being the last; then it is empty for everyone for `beats` |

`options` must include the skill's word: `Salvage` for Salvaging, `Fish` for Fishing.

## A fishing spot (NPC, from `npcs/fishing_spots.toml`)
```toml
[npc.eel_run]
name = "Eel run"
examine = "The water is doing something sinuous."
options = ["Fish"]
model = "spots/eel_run.tscn"
in_water = true
data.gather = { stat = "stat.fishing", level = 5, xp = 22, item = "item.raw_eel", tool = "item.eel_trap", chance = [60, 90] }
```
Place it on a water tile. To make it move, give the placement `route = [[x, y], ...]` (its other water tiles) and add
`drifts("npc.<key>")` to `scripts/server/skills/fishing_spots.luau`.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
```
In game: `::item pry_bar`, `::setlevel salvaging 20`, then walk to it and click.

## Traps
- Without `runs_dry` a thing never runs out. Only placed objects can; fishing spots drift instead.
- Beside the model, `<model>_spent.glb` is what is shown while it is picked clean. Without one it looks the same.
- A new level changes the "you can now salvage ..." messages; `server/src/world/scene.rs` tests some exactly
  (Fabrication 5, Cooking 15, and the junction's gather levels 1, 5, 15).
- If you place it in the junction, the object count test fails (see README).
