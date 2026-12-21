--!strict
-- Every making skill: cooking at a fire, fabricating at a bench, whatever a recipe's stat is (`start`, `got` and
-- `burnt` in its `data` are the lines). A turn takes `turn_beats` beats and turns the recipe's `inputs` into its
-- `output`, all or nothing; a recipe that `burns` may give the burnt thing and no XP instead. The engine keeps who is
-- busy; walking away or a fight ends this run through `interrupt`.

local Words = require("../shared/words")

local TICKS_PER_BEAT = 6
local NO_MATERIALS = "You don't have what you need for that."
local FULL = "Your inventory is full."

-- Percent chance a turn burns: `chance` at the recipe's level, falling evenly to nothing at `stops`.
local function burn_percent(chance: number, stops: number, level: number, needed: number): number
    local span = math.max(stops - needed, 1)
    local short = math.clamp(stops - level, 0, span)
    return chance * short // span
end

-- Why one of these cannot be made now, or nil.
local function problem(recipe: Recipe): string?
    local stat = def(recipe.stat)
    if level_of(recipe.stat) < recipe.level then
        return `You need a {stat.name} level of {recipe.level} to do that.`
    end
    if not fits({ take = recipe.inputs }) then
        return NO_MATERIALS
    end
    -- Whatever comes out of it has to have somewhere to go.
    if not fits({ take = recipe.inputs, give = { [recipe.output] = recipe.count } }) then
        return FULL
    end
    local burns = recipe.burns
    if burns ~= nil and not fits({ take = recipe.inputs, give = { [burns.item] = 1 } }) then
        return FULL
    end
    return nil
end

-- One turn's work. False if nothing changed.
local function turn_out(recipe: Recipe): boolean
    local stat = def(recipe.stat)
    local burns = recipe.burns
    -- What goes wrong over a fire comes out one at a time.
    if burns ~= nil then
        local percent = burn_percent(burns.chance, burns.stops, level_of(recipe.stat), recipe.level)
        if random(1, 100) <= percent then
            message(Words.line(stat.burnt, recipe.output))
            return exchange({ take = recipe.inputs, give = { [burns.item] = 1 } })
        end
    end
    message(Words.line(stat.got, recipe.output))
    if not exchange({ take = recipe.inputs, give = { [recipe.output] = recipe.count } }) then
        return false
    end
    add_xp(recipe.stat, recipe.xp)
    set_var("var.record_made", var("var.record_made") + 1)
    return true
end

on_event("make:*", function(e: MakeEvent)
    local recipe = e.recipe
    local why = problem(recipe)
    if why ~= nil then
        message(why)
        return
    end
    local stat = def(recipe.stat)
    animate("work")
    message(stat.start)
    -- nil asks for all there is.
    local left = e.amount
    local wait = stat.turn_beats * TICKS_PER_BEAT
    while true do
        wait_ticks(wait)
        why = problem(recipe)
        if why ~= nil then
            message(why)
            return
        end
        if not turn_out(recipe) then
            return
        end
        if left ~= nil then
            left -= 1
            if left == 0 then
                return
            end
        end
        -- Stop at once rather than a turn later. Running out is no surprise to someone who asked for all.
        why = problem(recipe)
        if why ~= nil then
            if not (left == nil and why == NO_MATERIALS) then
                message(why)
            end
            return
        end
    end
end)
