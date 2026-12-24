# Economy: where items come from and where they go

Every movement is in the `item_audit` table (`docs/design/persistence.md`). Keep this list current: inflation is
controlled by knowing both columns.

## Sources
| Source | Items | Audit reason |
|---|---|---|
| Gathering, with no limit | scrap steel, copper wire, spring steel, solar cell, gear set, armour plate, servo motor, capacitor bank, coil winding, logic board, turbine blade, sealed core; twelve kinds of raw fish (`progression-ladders.md`) | `gather` |
| Making | tools (net, pot, rig, trawl, torch, spreader, lance), parts, armour, vibro blade, power packs, fish tins, fish oil, cooked and tinned fish, burnt fish | `craft` |
| Lying about, returning after a minute | cell, tin, rag, plank, ration bar, bin lid, pry bar, hand line | `pickup_spawn` |
| Bought from a shop's own stock | what `content/data/shops.toml` lists | `shop_buy` |
| Selling to a shop | Scrip, half an item's value | `shop_sell` |
| Quest and job rewards | Scrip (Mara's errand, the crossing, Odum's jobs, Gus, the fixer's contracts) and quest items | `script` |
| Killing creatures | their drop tables | `npc_drop` |
| The fixer: markers for contracts, and what they buy (none of it sellable) | markers, gauntlets, jerky, mask | `script` |
| `::item` (dev servers only) | anything | `command` |
| Collected from the Exchange (moved from another player, not made) | anything tradeable, Scrip | `exchange_collect` |

Gathering is the main supply: a shop pays half an item's value (scrap 2, canal fish 3, mudcarp 9, spring steel 7 each)
with no limit. Making uses the materials up but gives things worth more (about 1.4 times the inputs on the upper
ladder), so it raises what a trip earns, and nothing yet wears out what is made. Eating and nails are the sinks combat
gives. A burnt fish is worth nothing. The things lying about are test supplies.

## Sinks
| Sink | Audit reason |
|---|---|
| Ingredients used in making | `craft` |
| A dropped item timing out | `despawn` |
| Buying from a shop | `shop_buy` (Scrip, the item's value) |
| Buying back from the cutters (three times value) | `buy_back` |
| Eating; a shot nail | `eat`, `shot` |
| The clinic's bill on a knock-out | `clinic_bill` |
| A lost recovery cache | `cache_lost` |
| Services (Dr. Lask, vending machines, fines) | `script` |
| Markers spent with the fixer, or to drop a contract | `script` |
| What was sold to a shop being cleared away | `shop_clear` |
| Handed to someone in a conversation (Mara takes a plank) | `script` |
| The Exchange's tax | `exchange_tax` |
| Left with the Exchange (held for other players, not destroyed) | `exchange_place` |

`drop` and `pickup` only move an item between hands and ground, `equip` and `unequip` between the inventory and the body,
`bank_deposit` and `bank_withdraw` between the character and the bank.

## Currency
**Scrip** is an ordinary stackable item: it takes a slot and can be dropped, and lost.

## Trading between players
Two people within 5 tiles, on their feet and at peace, can swap anything `tradeable`, Scrip included
(`server/src/world/trade.rs`). Nothing is a source or a sink: each side's save logs `trade_give` and `trade_receive`, and
the two saves are one transaction. There is no tax and no value check: the window shows what each side is worth at item
value and leaves the judging to the players.
- Ask by right-clicking somebody (or `/accept` their request). An offer only marks things in your pack; they stay yours
  until the swap. Dropping, eating or wearing one takes it out of the offer.
- Accept the offers, then confirm on a second screen where nothing can be changed. Any change to either offer undoes both
  acceptances, and what the other side changed is ringed until you accept again.
- It is off, with nothing moved, if either walks away, fights or is attacked, rides, opens a bank or shop, is knocked
  out or leaves, or either declines. A fight counts until 6 beats after the last blow.
- A swap happens only if both still carry what they offered and both have room once their own offer is gone.

## The Exchange
Offers left with a clerk (Sorrel, by the bank in Brakeman's Cross), matched whether or not anyone is there
(`server/src/world/exchange/`; numbers in `content/exchange.toml`).
- Six offers a character, each to buy or to sell one kind of `tradeable` thing, never Scrip, at a price for one. Placing takes
  the goods, or the Scrip for all of it at that price, out of the pack at once. The total never passes a stack of Scrip.
- An offer meets the best price on the other side, the oldest first among equals, and **the older offer's price** holds. Part
  fills are ordinary, nobody trades with themself, and a buyer who pays less than they bid gets the difference back.
- Goods, Scrip and change wait in the offer until collected at a clerk, as much as fits. Calling off puts the rest there too.
- **Tax**: 1 in 100 of what the seller gets from each trade, rounded down, and destroyed (`exchange_tax`). A sink, the only one
  between players.
- **Buying limit** per item in any 4 hours of world time, by value (1000 up to 10, 500 up to 50, 100 up to 150, 10 above).
- **Guide price**: the average of the last 20 trades of the item, its value until there are any.
- An item that may no longer be traded has its offers called off and their goods left to collect.

Nothing is a source. Items move pack → offer → pack (`exchange_place`, `exchange_collect`); inside the Exchange they change
owner, which `exchange_trades` records. Only what a character carries can be offered, and most materials do not stack, so a
sale of them is at most a pack's worth.

## Intended
From the project brief: what the game is meant to be. The rest of this file describes what exists.

### Economy
- **More of the Exchange** (built above): price history to look at, and clerks in other regions.
- NPC shops with stock and restock timers. 
- Currency (proposed): **Scrip**.
- Inflation control is a design concern. Track item sources and sinks in `docs/design/economy.md`.
