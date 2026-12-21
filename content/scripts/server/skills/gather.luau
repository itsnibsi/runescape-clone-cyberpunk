--!strict
-- Every gathering skill: salvaging a heap, fishing a spot, whatever a stat's `data` names (`gather` the option, `start`
-- and `got` the lines). A turn takes `turn_beats` beats; it brings one of the target's `item` by a chance that rises
-- evenly from `chance[1]` at the level it needs to `chance[2]` twenty levels above. The engine keeps who is busy;
-- walking away, a fight or a spot moving on ends this run through `interrupt`.

local Words = require("../shared/words")

local TICKS_PER_BEAT = 6
local CHANCE_SPAN = 20
local FULL = "Your inventory is full."

-- Percent chance a turn brings something.
local function percent(gather: Gather, level: number): number
    local above = math.min(math.max(level - gather.level, 0), CHANCE_SPAN)
    local low, high = gather.chance[1], gather.chance[2]
    return low + math.max(high - low, 0) * above // CHANCE_SPAN
end

-- Why this cannot be gathered now, or nil.
local function problem(gather: Gather): string?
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
    local gather = e.gather
    if gather == nil then
        return
    end
    local stat = def(gather.stat)
    local why = problem(gather)
    if why ~= nil then
        message(why)
        return
    end
    animate("work")
    message(stat.start)
    local turn = stat.turn_beats * TICKS_PER_BEAT
    while true do
        wait_ticks(turn)
        why = problem(gather)
        if why ~= nil then
            message(why)
            return
        end
        if random(1, 100) <= percent(gather, level_of(gather.stat)) then
            message(Words.line(stat.got, gather.item))
            if not exchange({ give = { [gather.item] = 1 } }) then
                return
            end
            add_xp(gather.stat, gather.xp)
            set_var("var.record_gathered", var("var.record_gathered") + 1)
            if not room(gather.item) then
                message(FULL)
                return
            end
        end
    end
end)
