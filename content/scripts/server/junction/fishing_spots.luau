-- The canal does not hold still. Every 1 to 3 minutes (100 to 300 beats) each spot tries another of its places,
-- which are set in the area scene.

local WAIT = { 100, 300 }

for _, spot in { "npc.fishing_spot", "npc.eel_run", "npc.deep_water" } :: { NpcKey } do
    on_npc_timer(spot, "move", WAIT, function()
        relocate()
    end)
end
