--!strict
-- Every gathering skill: salvaging a heap, fishing a spot, whatever a stat's `data` names (`gather` the option, `start`
-- and `got` the lines). A turn takes `turn_beats` beats; it brings one of the target's `item` by a chance that rises
-- evenly from `chance[1]` at the level it needs to `chance[2]` twenty levels above. The engine keeps who is busy;
-- walking away, a fight or a spot moving on ends this run through `interrupt`.

local TICKS_PER_BEAT = 6
local CHANCE_SPAN = 20
local FULL = "Your inventory is full."

-- "scrap_steel" as it is spoken of; a raw eel and a cooked eel are both an eel.
local function spoken(key: string): string
    local name = string.gsub(key, "^item%.", "")
    name = string.gsub(name, "^raw_", "")
    name = string.gsub(name, "^cooked_", "")
    return (string.gsub(name, "_", " "))
end

-- "an eel", "a pry bar", "nails".
local function with_article(name: string): string
    if string.sub(name, -1) == "s" then
        return name
    end
    local article = if string.find(string.sub(name, 1, 1), "[aeiou]") then "an" else "a"
    return article .. " " .. name
end

local function line(template: string, item: string): string
    local text = string.gsub(template, "{a_item}", with_article(spoken(item)))
    return (string.gsub(text, "{item}", spoken(item)))
end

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
        return `You need {with_article(spoken(tool_key))}.`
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
            message(line(stat.got, gather.item))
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
