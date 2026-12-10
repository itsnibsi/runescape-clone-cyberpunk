# Combat part 3: abilities

Status: **done, tried in play 2026-12-11.** Earlier: **approved 2026-12-10; built, waiting to be tried**. Follows `2026-12-08-combat.md`. Melee only; Ranged is part 4.

## What the player gets
- An **ability bar** (12 slots, keys 1-0, -, =) and an **ability book**, both movable windows. Drag from the book to
  the bar. Locked abilities show the level they need.
- An **adrenaline** orb under the health orb, and the same figure on the bar.

## Rules
- A press is the swing: it hits instead of the next auto-attack and restarts the swing timer. Autos fill the gaps.
- **Global cooldown** 3 beats. Some abilities also have their own cooldown.
- A press during a cooldown or while still walking up is **queued** (one, the latest) and fires when it can.
- With no target, the press is refused and says why at the bar.
- **Basic** builds 10 adrenaline, **threshold** spends 50, **ultimate** spends 100. Autos build 2.
- Adrenaline drains after 6 quiet beats. It and cooldowns are not saved.
- Any weapon or bare hands. NPCs get no abilities here (the scripted special is part 4).

## Settled while building
- Ordinary swings start the global cooldown too; without that, pressing right after each swing nearly doubled damage.
- Pressing what is waiting takes it back. In a fight, one without its adrenaline or cooldown is **armed** and goes once
  it can; it has its own place beside the next one, so building adrenaline does not drop it (the user's call to add).
- The bar starts with all eight on it, the locked ones showing their level.
- Brace and Second wind need no target.

## The eight (names are drafts; numbers are data, to tune in play)
| Name | Kind | Needs | Does |
|---|---|---|---|
| Haymaker | basic | Strength 1 | one hit, 130% max |
| Jab | basic | Attack 1 | one hit, much likelier to land |
| One-two | basic, cooldown | Attack 10 | two lighter hits |
| Gash | basic, cooldown | Strength 10 | bleeds over 10 beats |
| Brace | basic, cooldown | Defence 5 | halves damage taken for 5 beats |
| Hobble | threshold | Defence 15 | a hit; the target cannot swing for 5 beats |
| Sledge | threshold | Strength 20 | one hit, 250% max |
| Second wind | ultimate | Constitution 20 | heals 35% of maximum health |

## How it is built
- **Content:** `content/data/abilities.toml`, keys `ability.*`, ids locked, effects chosen from a fixed set (hit,
  hits, bleed, stun, guard, heal). `content-check` validates them.
- **Shared and server:** the maths in `shared::combat`; timers, queue and effects in the combat stage; abilities pay XP
  like any hit, bleeds included.
- **Protocol 26:** one intent (use ability); sync messages for adrenaline, cooldowns and active effects.
- **Saves:** no schema change. The bar's slots go in the saved interface layout.
- **Client:** the button and cooldown sweep react on the press; the server corrects them. Icons are drawn in code,
  effects are placeholders (behaviour first).

## Order and checks
1. Tests, then rules: global cooldown, queue, adrenaline, the three kinds.
2. Tests, then the effects; `::adrenaline <n>` for trying them.
3. Protocol, bar, book, orb; UI and world smoke tests, a screenshot.
4. One review of the diff; update `combat.md`, `protocol.md`, `tick-order.md`.

## Left out
Several bars, rebinding keys, area attacks, weapon-specific abilities, crits, the combat triangle.
