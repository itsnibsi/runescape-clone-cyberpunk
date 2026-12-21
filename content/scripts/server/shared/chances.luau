--!strict
-- The chances of a turn's work, in percent. `skills/chances.luau` offers them to the engine and the labs.

local Chances = {}

local CHANCE_SPAN = 20

-- A gathering turn brings something by `low` percent at the level it needs, rising evenly to `high` twenty levels above.
function Chances.gather(low: number, high: number, level: number, needed: number): number
    local above = math.clamp(level - needed, 0, CHANCE_SPAN)
    return low + math.max(high - low, 0) * above // CHANCE_SPAN
end

-- A turn over a fire burns by `chance` percent at the recipe's level, falling evenly to nothing at `stops`.
function Chances.burn(chance: number, stops: number, level: number, needed: number): number
    local span = math.max(stops - needed, 1)
    local short = math.clamp(stops - level, 0, span)
    return chance * short // span
end

return Chances
