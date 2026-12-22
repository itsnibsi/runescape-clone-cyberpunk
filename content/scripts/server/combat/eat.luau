--!strict
-- Eating: the engine takes the food and sets the delay; the food's hit points and what it says are here.
local Words = require("../shared/words")

on_event("eat:player", function(e: EatEvent)
    local healed = hp.heal(e.actor.id, e.heal)
    local food = Words.spoken(e.food)
    if healed > 0 then
        e.actor:message("You eat the " .. food .. ". It heals " .. healed .. ".")
    else
        e.actor:message("You eat the " .. food .. ".")
    end
end)
