# Add a combat ability

Data only, as long as it uses the effects that exist. It appears in the ability book by itself.

## Edit
- `content/data/abilities.toml`.
- Optional (GDScript): an icon in `client/scripts/ui/ability_icon.gd`; without one it shows a plain circle.

## Examples (real)
```toml
[ability.gash]
name = "Gash"
description = "A cut that goes on bleeding for a while."
kind = "basic"
stat = "stat.strength"
level = 10
cooldown = 14
hits = [80]
bleed = { percent = 100, beats = 10 }

[ability.brace]
name = "Brace"
description = "Cover up and take half the damage for a few moments."
kind = "basic"
stat = "stat.defence"
level = 5
cooldown = 25
guard = { percent = 50, beats = 5 }
```
| Field | Meaning |
|---|---|
| `kind` | `basic`, `threshold`, `ultimate`: how it uses adrenaline (`../design/combat.md`); or `implant` |
| `stat`, `level` | a `combat` skill that unlocks it. with `hits`, `stat.ranged` needs a gun and any other needs no gun |
| `cooldown` | beats |
| `hits` | up to 4 swings, each a percent (1..1000) of the normal max hit |
| `accuracy`, `bleed`, `stun` | only with `hits` |
| `guard`, `heal` | no target needed; `heal` is percent of max health |

Without `hits` it needs a `guard` or a `heal` (an implant ability may have `sure` instead), and works with or without a gun.

## Implant abilities
`kind = "implant"` takes `charge` (1..100) and no `stat`; it may use `sure` (next hit cannot miss). An item grants it with
`implant = { slot = "arms", load = 2, accuracy = 6, ability = "ability.clamp" }` (see `item.grip_brace`), and a script fits it
(`scripts/server/npcs/lask.luau`).

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
```
In game: `::setlevel strength 10`, `::adrenaline 100`, `::spawn feral_dog`, fight, press it.

## What needs code
A new kind of effect (pull, area damage, a drain) is not a field. The swing is script
(`scripts/server/shared/combat.luau`, using `hp.*` and `afflict`), but `afflict` only knows `bleed` and `stun`, and the
script gets the ability as a number, not its key. Plan on **Rust** for anything new.
