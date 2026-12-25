--!strict
-- Every attack, the player's and every creature's, goes through the one formula. A creature with its own way of fighting
-- binds `attack:<npc key>` instead (the exact key wins over `*`).
local Combat = require("../shared/combat")

on_event("attack:*", function(e: AttackEvent)
    Combat.blow(e.actor, e.target, 100, 0)
end)
