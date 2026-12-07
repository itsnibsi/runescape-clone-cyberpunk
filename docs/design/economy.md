# Economy: where items come from and where they go

Every movement is in the `item_audit` table (`docs/design/persistence.md`). Keep this list current: inflation is
controlled by knowing both columns.

## Sources
| Source | Items | Audit reason |
|---|---|---|
| Lying in the yard, returning after a minute | scrap, wire, cell, tin, rag, wrench, plank, fish, ration bar, 1 Scrip, bin lid, hard hat, canvas pack, work gloves | `pickup_spawn` |
| `::item` (dev servers only) | anything | `command` |

The yard spawns are test supplies. Revisit them, the free Scrip above all, when gathering (step 12) and the shop exist.

## Sinks
| Sink | Audit reason |
|---|---|
| A dropped item timing out | `despawn` |

`drop` and `pickup` only move an item between hands and ground, `equip` and `unequip` between the inventory and the body,
`bank_deposit` and `bank_withdraw` between the character and the bank.

## Currency
**Scrip** is an ordinary stackable item: it takes a slot and can be dropped, and lost.
