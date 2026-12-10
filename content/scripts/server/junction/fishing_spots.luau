-- The canal does not hold still. Every 1 to 3 minutes (100 to 300 beats) each spot tries another of its places,
-- which are set in the area scene.

local WAIT = { 100, 300 }

-- A call each, not a loop: the type checker widens keys read from a table to plain strings.
local function drifts(spot: NpcKey)
    on_npc_timer(spot, "move", WAIT, function()
        relocate()
    end)
end

drifts("npc.fishing_spot")
drifts("npc.eel_run")
drifts("npc.deep_water")
