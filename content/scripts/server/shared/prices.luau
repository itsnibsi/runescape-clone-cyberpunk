--!strict
-- What things cost in a shop. `shops/trade.luau` charges and pays by these, and the client keeps its own copy to show
-- (`shared/src/shop.rs`): a test compares the two, so change both.

local Prices = {}

-- What a shop asks for one of something worth `value`.
function Prices.buy(value: number): number
    return value
end

-- What a shop pays for one. Nothing means it will not buy.
function Prices.sell(value: number): number
    return value // 2
end

-- What a buy-back counter asks for one, at `times` the usual price. Never free.
function Prices.buy_back(value: number, times: number): number
    return math.min(math.max(Prices.buy(value), 1) * times, 4294967295)
end

return Prices
