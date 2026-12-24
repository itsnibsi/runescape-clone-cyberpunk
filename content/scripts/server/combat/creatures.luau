--!strict
-- What each creature does in a fight besides its plain swings: the blows it shows first. `reach` 0 is one tile, and can be
-- parried; more is that many tiles each way, and cannot. Whoever is not here only swings (`attack.luau`).
local Tells = require("../shared/tells")

-- Lunges.
local DOG: Tells.Way = { every = 3, tells = { { beats = 2, reach = 0, power = 120 } } }
-- Rears up to bite.
local RAT: Tells.Way = { every = 3, tells = { { beats = 2, reach = 0, power = 110 } } }
-- Overhead, then a wide swing of the bar.
local SCAVENGER: Tells.Way = {
    every = 3,
    tells = { { beats = 2, reach = 0, power = 140 }, { beats = 3, reach = 1, power = 130 } },
}
-- Slow and heavy: hits the floor twice as hard as it swings.
local SWEEPER: Tells.Way = { every = 3, tells = { { beats = 3, reach = 0, power = 200 } } }
-- Slams the ground round it, then rams. Below half its health it does little else, and slams wider.
local SHUNTER: Tells.Way = {
    every = 3,
    tells = { { beats = 3, reach = 1, power = 150 }, { beats = 2, reach = 0, power = 140 } },
    hurt = 50,
    worse = {
        every = 2,
        tells = {
            { beats = 3, reach = 2, power = 160 },
            { beats = 2, reach = 0, power = 140 },
            { beats = 2, reach = 0, power = 140 },
        },
    },
}

local WAYS: { [string]: Tells.Way } = {
    ["npc.feral_dog"] = DOG,
    ["npc.slag_rat"] = RAT,
    ["npc.tower_rat"] = RAT,
    ["npc.scavenger"] = SCAVENGER,
    ["npc.floor_sweeper"] = SWEEPER,
    ["npc.yard_shunter"] = SHUNTER,
}

for npc, way in WAYS do
    on_event("attack:" .. npc, function(e: AttackEvent)
        Tells.fight(e, way)
    end)
end
