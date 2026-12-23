# Add an NPC (person or creature)

## Edit
- `content/data/npcs/<area>.toml`: what it is.
- `content/maps/<sx>_<sy>.toml`: where it stands ([README](README.md#placing-it-in-the-world)).
- `content/scripts/server/npcs/<name>.luau`: only for dialogue with choices.

## A person with a few lines (from `npcs/city.toml`)
```toml
[npc.city_porter]
name = "Porter"
examine = "Carries other people's lives up stairs, by weight."
options = ["Talk to"]
model = "characters/hauler.tscn"
says = ["Lift's out. Lift's always out.", "Forty floors, one trunk, no tip.", "Mind the bags."]
```
No script needed: `says` is spoken one line per "Talk to". Required: `name`, `examine`, `model` (a file under
`client/models/` with `Idle`, `Walk`, `Run` clips). Also: `role` (shown under the name), `facing`, `size`, `clinic`.

## A creature with drops (from `npcs/creatures.toml`)
```toml
[npc.slag_rat]
name = "Slag rat"
examine = "Warm to the touch, you imagine. Don't."
options = ["Attack"]
combat_level = 2
model = "creatures/slag_rat.tscn"
fight = { health = 25, attack = 2, strength = 2, defence = 1, speed = 4, leash = 6, respawn = 25, drops = { main = [
    { item = "item.copper_wire", count = [1, 2], weight = 4 },
    { item = "item.rag", weight = 3 },
], nothing = 5 } }
```
`always = [...]` drops every time; then one pick from `main` by weight (`nothing` is the weight of no drop).
`respawn` and `speed` are in beats. `sight = N` makes it attack first (needs `combat_level`).
How it attacks is shared (`scripts/server/combat/attack.luau`); a creature of its own can bind `attack:npc.<key>`.

## Dialogue with choices (from `scripts/server/quests/mara_errand.luau`)
```lua
on_npc("npc.dockhand_mara", "Talk to", function()
    say("Forty-one. It was forty-one yesterday.")
    if options("Forty-one what?", "I'll leave you to it.") == 1 then
        say("Crates. Paid for. Not collected.")
    end
end)
```
The script replaces `says`. The option (`"Talk to"`) must be in the NPC's `options`.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
cargo run -q -p studio -- sim loot npc.slag_rat      # creatures: chance per drop
```
In game: `::spawn slag_rat`, `::drops slag_rat`.

## Traps
- Only one handler per NPC option, across all scripts. An NPC that a quest talks through cannot get a second one.
- A creature needs `"Attack"` in `options`; `health`, `attack`, `strength`, `defence`, `speed`, `leash` at least 1.
- `check` fails if nobody can walk to where you placed it.
- Do not place it in the junction without updating the test that lists its people (see README).
- Options that work with no script: `Talk to`, `Attack`, `Bank`, `Trade` (with `shop`, see [shop.md](shop.md)).
