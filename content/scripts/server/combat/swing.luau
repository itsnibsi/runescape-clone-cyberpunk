--!strict
-- Every swing, the player's and every creature's, and every ability, goes through the one formula. A creature with its own way
-- of fighting binds `swing:<npc key>` instead (the exact key wins over `*`).
local Combat = require("../shared/combat")

on_event("swing:*", function(e: SwingEvent)
    if e.option == "" then
        Combat.blow(e.actor, e.target, 100, 0)
    else
        Combat.ability(e.actor, e.target, e.option)
    end
end)
