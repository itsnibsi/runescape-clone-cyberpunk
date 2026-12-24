--!strict
-- The collectors, who want sets of restored finds and pay in finder's chits, and what the chits buy
-- (docs/design/skills.md, "Collectors"). Names and lines are working text.

local Collections = require("../shared/collections")
local Words = require("../shared/words")

type Voice = { wanting: string, partly: string, finished: string }

local CHIT = "item.finders_chit"
local STAT = "stat.excavation"

local function listed(names: { string }): string
    if #names < 2 then
        return names[1] or ""
    end
    return table.concat(names, ", ", 1, #names - 1) .. " and " .. names[#names]
end

local function named(item: ItemKey): string
    return Words.with_article(Words.spoken(item))
end

local function label(set: Collections.Set): string
    return `{set.name} ({Collections.count_in(set, var(set.pieces_var))} of {#set.pieces})`
end

-- Everything carried that the set still wants goes in one exchange, so it is paid whole or not at all.
local function look_at(set: Collections.Set, voice: Voice)
    local bits = var(set.pieces_var)
    local after = bits
    local take: { [ItemKey]: number } = {}
    local pay = 0
    local missing, carried = {}, {}
    for index, piece in set.pieces do
        if not Collections.is_in(bits, index) then
            table.insert(missing, named(piece.item))
            if has(piece.item) then
                table.insert(carried, named(piece.item))
                take[piece.item] = 1
                pay += piece.chits
                after = Collections.with(after, index)
            end
        end
    end
    message(`{set.name} still wants {listed(missing)}.`)
    if #carried == 0 then
        say(voice.wanting)
        return
    end
    local finished = Collections.count_in(set, after) == #set.pieces
    if finished then
        pay += set.bonus
    end
    local offered = if #carried > 2 then `all {#carried}` else listed(carried)
    if options(`Hand over {offered}. ({pay} chits)`, "Not yet.") == 2 then
        return
    end
    if not exchange({ take = take, give = { [CHIT] = pay } }) then
        return
    end
    set_var(set.pieces_var, if finished then 0 else after)
    if finished then
        add_xp(STAT, set.xp)
        message(`{set.name} is complete: {pay} finder's chits. It can be filled again.`)
        say(voice.finished)
    else
        message(`You are paid {pay} finder's chit{if pay == 1 then "" else "s"}.`)
        say(voice.partly)
    end
end

-- What chits buy.

local STEADY, RECEIVER, PICK = 15, 30, 60

-- One already bought is shown locked, so it cannot be picked again.
local function tune(key: "var.dig_steady" | "var.dig_receiver", price: number, does: string)
    if exchange({ take = { [CHIT] = price }, give = {} }) then
        set_var(key, 1)
        message(does)
        say("There. It'll sulk for a minute, then it'll be better.")
    else
        say(`{price} chits. You're not there yet.`)
    end
end

local function counter()
    local function tuning(name: string, key: "var.dig_steady" | "var.dig_receiver", price: number): Option
        return if var(key) == 1 then { text = name, locked = "done" } else { text = `{name} ({price} chits)` }
    end
    local pick = options(
        tuning("Steady the drone", "var.dig_steady", STEADY),
        tuning("Better receiver", "var.dig_receiver", RECEIVER),
        `Survey pick ({PICK} chits)`,
        "Nothing today."
    )
    if pick == 1 then
        tune("var.dig_steady", STEADY, "Your survey drone will stay longer over a spot.")
    elseif pick == 2 then
        tune("var.dig_receiver", RECEIVER, "Your survey drone's signal will climb faster.")
    elseif pick == 3 then
        if exchange({ take = { [CHIT] = PICK }, give = { ["item.survey_pick"] = 1 } }) then
            say("Mind the point. It finds things. Feet, mostly.")
        elseif has(CHIT, PICK) then
            say("With which hand? Make some room.")
        else
            say(`{PICK} chits. You're not there yet.`)
        end
    end
end

local WEN: Voice = {
    wanting = "Bring them working. Broken ones I can find by falling over.",
    partly = "Look at that. Somebody used to be annoyed by this every single day.",
    finished = "That's the lot. I'll put them where people can walk past them. That's all they ever wanted.",
}

on_npc("npc.collector_wen", "Talk to", function()
    say("I collect ordinary days. Got any?")
    local pick = options(
        label(Collections.COUNTER),
        label(Collections.OFFICE),
        "What do chits buy?",
        "Who pays for this?",
        "Not today."
    )
    if pick == 1 then
        look_at(Collections.COUNTER, WEN)
    elseif pick == 2 then
        look_at(Collections.OFFICE, WEN)
    elseif pick == 3 then
        counter()
    elseif pick == 4 then
        say("Diggers do. A chit says you found something, and other diggers will do you a favour for one.")
        say("It's not money. Money's for things people already want.")
    end
end)

local IDRIS: Voice = {
    wanting = "Not the shell. The hum. Bring it to me when it hums.",
    partly = "Listen. No, properly. It's been waiting to do that for sixty years.",
    finished = "All of it, running at once. I may need a moment. And a bigger fuse.",
}

on_npc("npc.collector_idris", "Talk to", function()
    say("Shh. That one's nearly awake.")
    local pick =
        options(label(Collections.MACHINES), label(Collections.EVERYTHING), "Where do I spend chits?", "I'll be quiet.")
    if pick == 1 then
        look_at(Collections.MACHINES, IDRIS)
    elseif pick == 2 then
        look_at(Collections.EVERYTHING, IDRIS)
    elseif pick == 3 then
        say("Wen, by the kiosks past the rails. Wen has the drawer with the good parts in.")
    end
end)
