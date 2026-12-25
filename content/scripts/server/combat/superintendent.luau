--!strict
-- The Superintendent, one boss for five (docs/design/combat.md, "The Superintendent"), and the only creature that does more
-- than swing. Every third attack is a slam, shown on the floor first, on everybody round it; walk out from under it. Then
-- it turns on somebody else. Hurt, it slams wider and calls the sweepers in.
local Combat = require("../shared/combat")

-- How many beats a slam is shown for, and what it does in percent of the largest plain blow.
local WARNING = 3
local POWER = 170
-- How many tiles each way it takes in, and how many once hurt.
local REACH = 2
local WIDE = 3

-- How far it looks for somebody else to turn on.
local ROOM = 20
-- At or under these percents of its health it slams wider, and calls.
local HURT = 60
-- Every so many attacks, that many sweepers.
local CALL_EVERY = 12
local CALLED = 2

local function slam(e: AttackEvent, reach: number)
    mark(e.target, WARNING, reach)
    wait_ticks(WARNING * 6)
    -- Asked first: `on_mark` ends it.
    local under = players_marked()
    if on_mark(e.target) then
        Combat.heavy(e.actor, e.target, POWER)
    else
        hp.strike(e.target, 0, "miss")
    end
    for _, other in under do
        if other ~= e.target.id then
            Combat.heavy(e.actor, other, POWER)
        end
    end
end

on_event("attack:npc.superintendent", function(e: AttackEvent)
    local worn = hp.get(e.actor) * 100 <= hp.max(e.actor) * HURT
    if worn and e.nth % CALL_EVERY == 0 then
        call_in("npc.floor_sweeper", CALLED)
    end
    if e.nth % 3 ~= 0 then
        Combat.blow(e.actor, e.target, 100, 0)
        return
    end
    slam(e, if worn then WIDE else REACH)
    local here = players_near(ROOM)
    if #here > 1 then
        go_for(here[random(#here)])
    end
end)
