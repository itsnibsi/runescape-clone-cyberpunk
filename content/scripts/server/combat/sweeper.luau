--!strict
-- The floor sweeper: every third attack is a heavy one. It stops, marks the tile you stand on, and hits it twice as hard
-- three beats later. Stay and it always lands; step off and it hits the floor.
local Combat = require("../shared/combat")

local EVERY = 3
local BEATS = 3
local POWER = 200

on_event("attack:npc.floor_sweeper", function(e: AttackEvent)
    if e.nth % EVERY ~= 0 then
        Combat.blow(e.actor, e.target, 100, 0)
        return
    end
    mark(e.target, BEATS)
    wait_ticks(BEATS * 6)
    if on_mark(e.target) then
        Combat.heavy(e.actor, e.target, POWER)
    else
        hp.strike(e.target, 0, "miss")
    end
end)
