--!strict
-- Every ordinary swing, the player's and every creature's, goes through the one formula. A creature with its own way
-- of fighting binds `swing:<npc key>` instead (the exact key wins over `*`).
local Combat = require("../shared/combat")

on_event("swing:*", function(e: SwingEvent)
    Combat.blow(e.actor, e.target, 100, 0)
end)
