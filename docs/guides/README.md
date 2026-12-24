# How to add things

One short guide per job. All of them add TOML (and sometimes Luau) under `content/`.

| I want to add | Guide |
|---|---|
| an item (material, food, weapon, clothing) | [item.md](item.md) |
| a person or creature, with drops and dialogue | [npc.md](npc.md) |
| something to salvage or fish | [gathering.md](gathering.md) |
| something to make at a station | [recipe.md](recipe.md) |
| a skill | [skill.md](skill.md) |
| a shop | [shop.md](shop.md) |
| a quest | [quest.md](quest.md) |
| a combat ability | [ability.md](ability.md) |
| a server for others to join | [host.md](host.md) |

## The loop (same for every guide)
1. Edit the files. `cargo run -q -p studio -- new <item|npc|object|recipe|quest> <name>` writes a starter that passes checks
   (into `unsorted.toml` for the first four).
2. `cargo run -p content-check -- --write`: gives new keys their ids, rewrites the script typings and schemas.
3. `cargo run -p content-check`: validates everything.
4. `cargo test -p server`: **do not skip.** Several tests count what is in the shipped world (see each guide's traps), and
   `studio check --changed` does not run them when only `content/` changed.
5. `cargo run -q -p studio -- play`. Data (`content/data`, maps) needs a restart; scripts reload on a dev server
   (or `::reload`). Useful chat commands: `::item <name> [n]`, `::spawn <npc name>`, `::tele x y`, `::setlevel <skill> <n>`.

Commit `content/ids.lock`, `content/schemas/` and `content/scripts/types/server.d.luau` along with your change.

## Rules that always apply
- A key is `kind.name` (lowercase, digits, `_`), defined once, in any `.toml` under `content/data/`.
- Never edit `ids.lock` by hand. To rename: rename in the TOML, then `cargo run -p content-check -- --rename item.old item.new`.
  To delete: remove it from the TOML, then `-- --retire item.old`. A retired key cannot be reused.
- A misspelt field is an error. Free fields go in `[<key>.data]` (whole numbers only, no fractions).

## Placing it in the world
A definition does nothing until it stands somewhere. Add to the map file `content/maps/<sx>_<sy>.toml`, where
`sx = floor(x / 64)`, `sy = floor(y / 64)`. Coordinates are world tiles. (The "Generated, do not edit" line at the top of
these files is out of date: they are the source now, see `../design/maps.md`.)

```toml
[[npc]]
key = "npc.dockhand_mara"
x = 22
y = 18
# wander = 2                      strolls up to 2 tiles
# route = [[60, 32], [105, 31]]   or walks these in turn

[[object]]
key = "object.slag_heap"          # copy a real line from any map file
x = 100
y = 20
rot = 0                           # 0 to 3 quarter turns, required

[[item]]                          # lies on the ground and comes back
key = "item.pry_bar"
x = 101
y = 20
```

**Trap:** the junction (x 0..95, y -12..63) has a test with exact lists of its people and clickable objects
(`server/src/world/scene.rs`, `the_junction_has_its_people_and_heaps_all_reachable`). Place new things elsewhere, or
update that test.

More: `../design/content.md` (formats, error codes), `../design/scripting.md` (Luau calls), `../design/maps.md`.
