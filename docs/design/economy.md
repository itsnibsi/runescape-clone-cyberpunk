# Economy: where items come from and where they go

Every movement is in the `item_audit` table (`docs/design/persistence.md`). Keep this list current: inflation is
controlled by knowing both columns.

## Sources
| Source | Items | Audit reason |
|---|---|---|
| Gathering, with no limit | scrap steel, copper wire, spring steel, solar cell, gear set, armour plate, servo motor, capacitor bank, coil winding, logic board, turbine blade, sealed core; twelve kinds of raw fish (`progression-ladders.md`) | `gather` |
| Making | tools (net, pot, rig, trawl, torch, spreader, lance), parts, armour, vibro blade, power packs, fish tins, fish oil, cooked and tinned fish, burnt fish | `craft` |
| Lying about, returning after a minute | cell, tin, rag, plank, ration bar, bin lid, pry bar, hand line | `pickup_spawn` |
| Bought from a shop's own stock | ration bar, rag, work gloves, hard hat, canvas pack, pipe wrench, pry bar, hand line | `shop_buy` |
| Selling to a shop | Scrip, half an item's value | `shop_sell` |
| Mara's errand, once per character | 10 Scrip | `script` |
| `::item` (dev servers only) | anything | `command` |

Besides that one payment, selling is the only source of Scrip. Gathering is now the main supply: Bel pays half an item's
value (scrap 2, canal fish 3, mudcarp 9, spring steel 7 each) with no limit. Making uses the materials up but gives
things worth about half as much again (a welding mask fetches 20 for 16 of salvage, cooked mudcarp 13 for 9), so it
raises what a trip earns, and nothing yet wears out or eats what is made. Combat should supply those sinks. A burnt fish
is worth nothing. The things still lying about are test supplies.

## Sinks
| Sink | Audit reason |
|---|---|
| Ingredients used in making | `craft` |
| A dropped item timing out | `despawn` |
| Buying from a shop | `shop_buy` (Scrip, the item's value) |
| What was sold to a shop being cleared away | `shop_clear` |
| Handed to someone in a conversation (Mara takes a plank) | `script` |

`drop` and `pickup` only move an item between hands and ground, `equip` and `unequip` between the inventory and the body,
`bank_deposit` and `bank_withdraw` between the character and the bank.

## Currency
**Scrip** is an ordinary stackable item: it takes a slot and can be dropped, and lost.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Economy
- **The Exchange** (Grand Exchange-style): buy and sell offers matched automatically, partial fills, buy limits
  per item per time window, and a small **tax as an item sink**. Price history per item.
- NPC shops with stock and restock timers. Player-to-player trade window with two-step confirmation.
- Currency (proposed): **Scrip**.
- Inflation control is a design concern. Track item sources and sinks in `docs/design/economy.md`.
