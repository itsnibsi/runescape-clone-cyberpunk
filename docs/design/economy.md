# Economy: where items come from and where they go

Every movement is in the `item_audit` table (`docs/design/persistence.md`). Keep this list current: inflation is
controlled by knowing both columns.

## Sources
| Source | Items | Audit reason |
|---|---|---|
| Lying in the yard, returning after a minute | scrap, wire, cell, tin, rag, plank, fish, ration bar, bin lid | `pickup_spawn` |
| Bought from a shop's own stock | ration bar, rag, work gloves, hard hat, canvas pack, pipe wrench | `shop_buy` |
| Selling to a shop | Scrip, half an item's value | `shop_sell` |
| Mara's errand, once per character | 10 Scrip | `script` |
| `::item` (dev servers only) | anything | `command` |

Besides that one payment, selling is the only source of Scrip. Collecting the whole yard earns about 15 a minute, with no limit on how long: the
yard spawns are test supplies, to be revisited when gathering (step 12) exists.

## Sinks
| Sink | Audit reason |
|---|---|
| A dropped item timing out | `despawn` |
| Buying from a shop | `shop_buy` (Scrip, the item's value) |
| What was sold to a shop being cleared away | `shop_clear` |
| Handed to someone in a conversation (Mara takes a plank) | `script` |

`drop` and `pickup` only move an item between hands and ground, `equip` and `unequip` between the inventory and the body,
`bank_deposit` and `bank_withdraw` between the character and the bank.

## Currency
**Scrip** is an ordinary stackable item: it takes a slot and can be dropped, and lost.
