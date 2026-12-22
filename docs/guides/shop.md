# Add a shop

A shop is data only. What every shop charges and refuses is one script, `content/scripts/server/shops/trade.luau`.

## Edit
- `content/data/shops.toml`: the shelf.
- `content/data/npcs/<area>.toml`: the keeper.
- A map file, to place the keeper.

## Example (real)
```toml
# shops.toml
[shop.market_food]
name = "Food stall"
stock = [{ item = "item.ration_bar", count = 30 }, { item = "item.empty_tin", count = 10 }]

# npcs/city.toml
[npc.city_cook]
name = "Noodle cook"
examine = "Has one pot and total confidence."
options = ["Trade", "Talk to"]
role = "Food stall"
shop = "shop.market_food"
model = "characters/worker.tscn"
says = ["Sit or don't. There's nowhere to sit.", "Broth's from this morning. Some morning."]
```

## How it behaves
- The shelf is shared. A player pays the item's `value` in Scrip and is paid half (rounded down) when selling.
- A sold-out line comes back one every 30 s; things sold to the shop are cleared one every 60 s.
- A shop may set its own times: `restock_beats = 10` (default 50) and `clear_beats = 20` (default 100), 6 ticks a beat.
- The currency and what is refused are in `shops/trade.luau`; prices are `shared/prices.luau`. The client shows prices
  from its own copy in `shared/src/shop.rs`, so a price change **needs that changed too** (a test fails until it is).
- A shop with rules of its own binds `on_event("buy:shop.<name>", ...)` or `sell:` and calls `trade(price, currency)`
  (`../design/scripting.md`, Buying and selling).
- `buy_back = 3` instead of `stock` makes a buy-back counter: it sells what is held for that player, at 3x, and buys nothing (`shop.market_cutters`).

## Rules the check enforces
- `Trade` in `options` and `shop = ...` always come together.
- At most 40 lines; each item once, `tradeable`, `value` above 0, not Scrip, `count` at least 1.

## Check
```
cargo run -p content-check -- --write
cargo run -p content-check
cargo test -p server
```
In game: `::item scrip 500`, then walk to the keeper and Trade.

## Traps
- `shop.junction_stall` has a test expecting exactly 10 lines (`server/src/world/scene.rs`). Adding to Bel's stall fails it.
- Selling recipe inputs can break the "crafting from shop stock must not profit" test ([recipe.md](recipe.md)).
