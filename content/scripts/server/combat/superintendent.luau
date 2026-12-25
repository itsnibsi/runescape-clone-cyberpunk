--!strict
-- The Superintendent, one boss for five (docs/design/combat.md, "The Superintendent"). Every third attack is shown first, in
-- turn: a wide slam on everybody round it, an aimed blow, then it turns on somebody else. Whoever is
-- turned on parries for the whole group, since a good answer leaves it open to all. Hurt, it calls the sweepers in.
local Tells = require("../shared/tells")

local SLAM: Tells.Tell = { beats = 3, reach = 2, power = 170, all = true }
local WIDE: Tells.Tell = { beats = 3, reach = 3, power = 170, all = true }
local RAM: Tells.Tell = { beats = 2, reach = 0, power = 180 }

-- How far it looks for somebody else to turn on.
local ROOM = 20
-- At or under these percents of its health it slams wider, and calls.
local HURT = 60
-- Every so many attacks, that many sweepers.
local CALL_EVERY = 12
local CALLED = 2

local WHOLE: Tells.Way = { every = 3, tells = { SLAM, RAM } }
local WORN: Tells.Way = { every = 3, tells = { WIDE, RAM, RAM } }

on_event("attack:npc.superintendent", function(e: AttackEvent)
    local worn = hp.get(e.actor) * 100 <= hp.max(e.actor) * HURT
    if worn and e.nth % CALL_EVERY == 0 then
        call_in("npc.floor_sweeper", CALLED)
    end
    Tells.fight(e, if worn then WORN else WHOLE)
    -- After every shown blow it picks who is next.
    if e.nth % 3 == 0 then
        local here = players_near(ROOM)
        if #here > 1 then
            go_for(here[random(#here)])
        end
    end
end)
