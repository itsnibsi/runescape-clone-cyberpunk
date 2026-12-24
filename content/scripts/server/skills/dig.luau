--!strict
-- Excavation's hotspots (docs/design/skills.md, "Digging"). A turn uncovers a little more of what is buried, by the
-- tool's `precision`; at the spot's `depth` a broken find comes out. On the way there are materials and spoil. Your
-- survey drone hovers over one spot of the kind you are digging, and moves: dig under it and its signal climbs.
-- The spots do not run out and are nobody's: what is uncovered, and the drone, are each player's own.
-- A hotspot is `data.gather` (its material, and the level, tool and XP of a turn) and `data.dig` (the rest).

local Chances = require("../shared/chances")
local Digs = require("../shared/digs")
local Words = require("../shared/words")

local TICKS_PER_BEAT = 6
local STAT = "stat.excavation"
local FULL = "Your inventory is full."
-- Best first.
local TOOLS: { ItemKey } = { "item.survey_pick", "item.site_pick", "item.site_brush" }

type Dig = {
    -- The var that keeps how far this kind of spot is uncovered.
    progress: string,
    depth: number,
    spoil: number,
    finds: { ItemKey },
    -- The number of the first of `places`, among all spots of every kind; the drone's var holds one of them.
    first: number,
    places: { { number } },
}

local function precision(): number?
    for _, key in TOOLS do
        if tool(key) then
            return def(key).precision
        end
    end
    return nil
end

local function problem(gather: Gather, dig: Dig): string?
    if level_of(STAT) < gather.level then
        return `You need an Excavation level of {gather.level} to do that.`
    end
    if precision() == nil then
        return "You need a site brush."
    end
    -- What is lifted out needs a slot of its own.
    if not room(dig.finds[1]) then
        return FULL
    end
    return nil
end

-- Which of all the spots this is.
local function number_of(dig: Dig, x: number, y: number): number
    for index, place in dig.places do
        if place[1] == x and place[2] == y then
            return dig.first + index - 1
        end
    end
    return 0
end

local function among(dig: Dig, spot: number): boolean
    return spot >= dig.first and spot < dig.first + #dig.places
end

-- Send the drone to one of these spots, but not to `leaving`.
local function send_drone(dig: Dig, leaving: number)
    local others = {}
    for index = 1, #dig.places do
        local spot = dig.first + index - 1
        if spot ~= leaving then
            table.insert(others, spot)
        end
    end
    if #others > 0 then
        set_var("var.dig_drone", others[random(#others)])
    end
end

local function give(item: ItemKey): boolean
    return exchange({ give = { [item] = 1 } })
end

local function turn(gather: Gather, dig: Dig, here: number)
    local under = var("var.dig_drone") == here
    local signal = Digs.signal(var("var.dig_signal"), under, var("var.dig_receiver") == 1)
    local reach, xp = Digs.turn(precision() or 0, gather.xp, signal)
    local peak = signal >= Digs.SIGNAL_FULL
    if peak then
        signal = Digs.SIGNAL_AFTER_FULL
        reach *= 2
        message("The drone's signal peaks. You go straight to it.")
    end
    set_var("var.dig_signal", signal)
    add_xp(STAT, xp)

    if peak or random(100) <= Chances.gather(gather.chance[1], gather.chance[2], level_of(STAT), gather.level) then
        if give(gather.item) then
            message(`You pick out {Words.with_article(Words.spoken(gather.item))}.`)
        end
    end
    if random(100) <= dig.spoil then
        give("item.spoil")
    end

    local progress: any = dig.progress
    local before = var(progress)
    local after = before + reach
    if after >= dig.depth then
        local find = dig.finds[random(#dig.finds)]
        if give(find) then
            set_var(progress, 0)
            set_var("var.record_gathered", var("var.record_gathered") + 1)
            message(`You lift out {Words.with_article(Words.spoken(find))}. It has seen better days.`)
        else
            -- One turn from done: it is still there when there is room.
            set_var(progress, dig.depth - 1)
        end
    else
        set_var(progress, after)
        if before * 2 < dig.depth and after * 2 >= dig.depth then
            message("There is an edge under your brush. Something is down there.")
        end
    end

    local moves = if var("var.dig_steady") == 1 then Digs.DRONE_MOVES_STEADY else Digs.DRONE_MOVES
    if under and random(moves) == 1 then
        send_drone(dig, here)
        message("Your survey drone drifts off to another spot.")
    end
end

local function digs(object: ObjectKey)
    on_event(`work:{object}`, function(e: WorkEvent)
        local data = def(object)
        local gather, dig = data.gather :: Gather, data.dig :: Dig
        local why = problem(gather, dig)
        if why ~= nil then
            message(why)
            return
        end
        local target = e.target :: Placed
        local here = number_of(dig, target.x, target.y)
        animate("work")
        message(def(STAT).start)
        if not among(dig, var("var.dig_drone")) then
            set_var("var.dig_signal", 0)
            send_drone(dig, here)
            message("Your survey drone goes up and settles over a spot nearby. Dig where it hovers.")
        end
        while true do
            wait_ticks(def(STAT).turn_beats * TICKS_PER_BEAT)
            why = problem(gather, dig)
            if why ~= nil then
                message(why)
                return
            end
            turn(gather, dig, here)
        end
    end)
end

digs("object.dig_kiosk")
digs("object.dig_office")
digs("object.dig_server_room")

-- The sieve: ten of spoil at a time, for one material of the sites you are good enough for.
local SIEVED: { { level: number, item: ItemKey } } = {
    { level = 1, item = "item.plastic_offcut" },
    { level = 5, item = "item.circuit_shard" },
    { level = 15, item = "item.glass_lens" },
}
local SPOIL = 10

on_object("object.spoil_sieve", "Sift", function()
    if not has("item.spoil", SPOIL) then
        message(`The sieve wants {SPOIL} buckets of spoil at a time.`)
        return
    end
    message("You tip the spoil in and shake.")
    while has("item.spoil", SPOIL) do
        wait_ticks(2 * TICKS_PER_BEAT)
        local known = 0
        for _, sieved in SIEVED do
            if level_of(STAT) >= sieved.level then
                known += 1
            end
        end
        local item = SIEVED[random(known)].item
        if not exchange({ take = { ["item.spoil"] = SPOIL }, give = { [item] = 1 } }) then
            message(FULL)
            return
        end
        message(`The sieve keeps {Words.with_article(Words.spoken(item))}.`)
    end
end)
