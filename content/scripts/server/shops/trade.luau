--!strict
-- Every shop: "Trade" opens the keeper's shelf, and each buy and sell is priced or refused here. The engine does the
-- trade itself (`trade`), as many as fit. A shop with rules of its own binds `buy:shop.<key>` or `sell:shop.<key>`.

local Prices = require("../shared/prices")

-- What shops take and pay in.
local CURRENCY: ItemKey = "item.scrip"
local NO_ROOM = "Your inventory is full."

on_formula("buy_price", Prices.buy)
on_formula("sell_price", Prices.sell)
on_formula("buy_back_price", Prices.buy_back)

on_npc("*", "Trade", function()
    if not open_shop() then
        message("Nothing interesting happens.")
    end
end)

on_event("buy:*", function(event: TradeEvent)
    local counter = event.buy_back > 0
    local price = if counter then Prices.buy_back(event.value, event.buy_back) else Prices.buy(event.value)
    if price == 0 then
        return
    end
    local result = trade(price, CURRENCY)
    -- A counter holds only what was lost, so running out of it is no surprise.
    if result == "stock" and not counter then
        message(`{event.keeper} has none left.`)
    elseif result == "money" then
        message("You can't afford that.")
    elseif result == "room" then
        message(NO_ROOM)
    end
end)

on_event("sell:*", function(event: TradeEvent)
    if event.buy_back > 0 then
        message("They only sell things back here.")
        return
    end
    if not event.tradeable or event.item == CURRENCY then
        message(`{event.keeper} won't buy that.`)
        return
    end
    local price = Prices.sell(event.value)
    if price == 0 then
        message(`{event.keeper} won't pay for that.`)
        return
    end
    local result = trade(price, CURRENCY)
    if result == "purse" then
        message("You can't carry any more Scrip.")
    elseif result == "room" then
        message(NO_ROOM)
    elseif result == "shelf" then
        message(`{event.keeper} has no room for that.`)
    end
end)
