--!strict
-- Anything with an "Exchange" option, a clerk or a terminal, opens the Exchange. Its numbers are in
-- `content/exchange.toml`.

local function open()
    if not open_exchange() then
        message("The Exchange is shut.")
    end
end

on_object("*", "Exchange", open)
on_npc("*", "Exchange", open)
