--!strict
-- Every gathering skill: salvaging a heap, fishing a spot, whatever a stat's `data` names (`gather` the option, `start`
-- and `got` the lines). What a thing gives is its `data.gather`: a turn takes `turn_beats` beats and brings one of
-- its `item` by a chance that rises evenly from `chance[1]` at the level it needs to `chance[2]` twenty levels above. The engine keeps who is busy;
-- walking away, a fight or a spot moving on ends this run through `interrupt`.
-- With `runs_dry = { one_in, beats }` each item has one chance in `one_in` of being the last: the thing is then picked
-- clean, for everyone, for `beats`.
-- With `ways` the thing is worked by any of those options, and each says what it does differently: `count` a success,
-- `chance`, `turn_beats`, and `noise`: how many tiles off a success is heard by what starts fights.

local Chances = require("../shared/chances")
local Words = require("../shared/words")

local TICKS_PER_BEAT = 6
local FULL = "Your inventory is full."
local EMPTY = "There is nothing left worth taking. Give it time."

-- Why this cannot be gathered now, or nil.
local function problem(gather: Gather): string?
    if exhausted() then
        return EMPTY
    end
    local stat = def(gather.stat)
    if level_of(gather.stat) < gather.level then
        return `You need a {stat.name} level of {gather.level} to do that.`
    end
    local tool_key = gather.tool
    if tool_key ~= nil and not tool(tool_key) then
        return `You need {Words.with_article(Words.spoken(tool_key))}.`
    end
    if not room(gather.item) then
        return FULL
    end
    return nil
end

on_event("work:*", function(e: WorkEvent)
    local gather = def(e.target.def).gather :: Gather?
    if gather == nil then
        return
    end
    local stat = def(gather.stat)
    local why = problem(gather)
    if why ~= nil then
        message(why)
        return
    end
    local way: Way = if gather.ways and gather.ways[e.option] then gather.ways[e.option] else {}
    animate("work")
    message(stat.start)
    local turn = (way.turn_beats or stat.turn_beats) * TICKS_PER_BEAT
    while true do
        wait_ticks(turn)
        why = problem(gather)
        if why ~= nil then
            message(why)
            return
        end
        local chance = way.chance or gather.chance
        if random(1, 100) <= Chances.gather(chance[1], chance[2], level_of(gather.stat), gather.level) then
            message(Words.line(stat.got, gather.item))
            -- As many as there is room for; `problem` has seen to it that one fits.
            local count = way.count or 1
            while count > 1 and not fits({ give = { [gather.item] = count } }) do
                count -= 1
            end
            if not exchange({ give = { [gather.item] = count } }) then
                return
            end
            add_xp(gather.stat, gather.xp * count)
            set_var("var.record_gathered", var("var.record_gathered") + count)
            if way.noise ~= nil and noise(way.noise) > 0 then
                message("Something heard that.")
            end
            local dry = gather.runs_dry
            if dry ~= nil and random(1, dry.one_in) == 1 and exhaust(dry.beats * TICKS_PER_BEAT) then
                message(EMPTY)
                return
            end
            if not room(gather.item) then
                message(FULL)
                return
            end
        end
    end
end)
