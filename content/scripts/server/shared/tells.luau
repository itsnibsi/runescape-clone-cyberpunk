--!strict
-- How creatures fight: plain swings, and every so often a blow that is shown first (a tell). One table says what each
-- kind does; `Tells.fight` is what `combat/creatures.luau` binds to their attacks.
local Combat = require("../shared/combat")

local Tells = {}

-- A blow that is shown: how long for, how many tiles each way it takes in (0 is one tile and can be parried), and what it
-- does, in percent of the largest plain one.
export type Tell = { beats: number, reach: number, power: number }
-- Every `every`-th attack is the next of `tells`, in turn. At or under `hurt` percent of its health it goes by `worse` instead.
export type Way = { every: number, tells: { Tell }, hurt: number?, worse: { every: number, tells: { Tell } }? }

function Tells.strike(e: AttackEvent, tell: Tell)
    mark(e.target, tell.beats, tell.reach)
    wait_ticks(tell.beats * 6)
    if on_mark(e.target) then
        Combat.heavy(e.actor, e.target, tell.power)
    else
        hp.strike(e.target, 0, "miss")
    end
end

function Tells.fight(e: AttackEvent, way: Way)
    local every, tells = way.every, way.tells
    local hurt, worse = way.hurt, way.worse
    if hurt and worse and hp.get(e.actor) * 100 <= hp.max(e.actor) * hurt then
        every, tells = worse.every, worse.tells
    end
    if e.nth % every ~= 0 then
        Combat.blow(e.actor, e.target, 100, 0)
        return
    end
    Tells.strike(e, tells[(e.nth // every - 1) % #tells + 1])
end

return Tells
