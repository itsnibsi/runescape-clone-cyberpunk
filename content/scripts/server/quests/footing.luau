--!strict
-- The Dead Tower's town, Footing: Reeve's board, handing in, and the two who live there from the start. Each line of the
-- board (`shared/footing.luau`) sets its own var when it is full, and the map does the rest: lamps, buildings and people
-- "appear when" that var is set.

local Footing = require("../shared/footing")
local Quest = require("../shared/quest")
local Words = require("../shared/words")
local footing = Quest.bind("var.footing_stage")

local function get(key: string): number
    return var(key :: any) :: any
end

local function set(key: string, value: number)
    (set_var :: any)(key, value)
end

local function plain(item: ItemKey): string
    return Words.spoken(item)
end

-- The town's stage follows from its lines, so no order of handing in can leave it behind.
local function move_on()
    if footing.get() == Stage.footing.asked and get("var.footing_lamp") > 0 then
        footing.set(Stage.footing.lamp)
    end
    if
        footing.get() == Stage.footing.lamp
        and get("var.footing_street") > 0
        and get("var.footing_kitchen") > 0
        and get("var.footing_band") > 0
    then
        footing.set(Stage.footing.lights)
        message("Every line under LIGHTS is struck through. In the tower, the pump hall door has power.")
    end
    if footing.get() == Stage.footing.lights and get("var.footing_tank") > 0 and get("var.footing_pumps") > 0 then
        footing.set(Stage.footing.water)
        message("Every line under WATER is struck through. Then, after a moment, underlined. Clinic is next.")
    end
    if footing.get() >= Stage.footing.water and get("var.footing_clinic_open") == 0 then
        set("var.footing_clinic_open", 1)
    end
    if
        footing.get() == Stage.footing.water
        and get("var.footing_beds") > 0
        and get("var.footing_machine") > 0
        and get("var.footing_broth") > 0
    then
        footing.set(Stage.footing.clinic)
        message("Every line under CLINIC is struck through. The place smells like soap and hot fish.")
    end
end

-- Takes as many of what one line still needs as the player carries; how many that was.
local function take(need: Footing.Need): number
    local missing = need.count - get(need.so_far)
    for count = missing, 1, -1 do
        if exchange({ take = { [need.item] = count } }) then
            set(need.so_far, get(need.so_far) + count)
            message(`Chalk on the board: {need.count - missing + count} of {need.count} {plain(need.item)}.`)
            return count
        end
    end
    return 0
end

local function full(line: Footing.Line): boolean
    for _, need in line.needs do
        if get(need.so_far) < need.count then
            return false
        end
    end
    return true
end

local function hand_in()
    if footing.get() == Stage.footing.not_started then
        message("Reeve clears their throat. Talk to them first.")
        return
    end
    local stage, given = footing.get(), 0
    for _, line in Footing.LINES do
        if line.stage == stage and get(line.done) == 0 then
            for _, need in line.needs do
                given += take(need)
            end
            if full(line) then
                set(line.done, 1)
                for stat, amount in line.xp or {} do
                    add_xp(stat :: any, amount)
                end
                message(line.result)
            end
        end
    end
    if given == 0 then
        message("Nothing on you that the board wants.")
    end
    move_on()
end

local function read()
    move_on()
    local stage, open = footing.get(), 0
    if stage == Stage.footing.not_started then
        say("Lists, in chalk. Every one of them is long. Reeve would know where to start.")
        return
    end
    for _, line in Footing.LINES do
        if line.stage == stage and get(line.done) == 0 then
            open += 1
            local parts = {}
            for _, need in line.needs do
                table.insert(parts, `{get(need.so_far)} of {need.count} {plain(need.item)}`)
            end
            say(`{line.title} {table.concat(parts, ", ")}.`)
        end
    end
    if open == 0 then
        if stage >= Stage.footing.clinic then
            say("LIGHTS, WATER, CLINIC. All struck through. Reeve has started a new page and won't show it yet.")
        else
            say("LIGHTS and WATER, both struck through. CLINIC is written underneath, and nothing under that yet.")
        end
    end
end

on_object("object.footing_board", "Hand in", hand_in)
on_object("object.footing_board", "Read", read)

-- A tool for whoever has none and could not buy one, so asking again and selling it makes no money.
local function lend(item: ItemKey, price: number): boolean
    return not owns(item) and not has("item.scrip", price) and exchange({ give = { [item] = 1 } })
end

local function lost_the_bar()
    if lend("item.pry_bar", 8) then
        say("Of course you did.")
    elseif owns("item.pry_bar") then
        say("You've got one. Look again.")
    else
        say("You've the price of one, or no room for one. Sutter sells them.")
    end
end

local function meet()
    say("New. Good. We're short.")
    while true do
        local pick = options("Short of what?", "Who are you?", "What's in the tower?", "What do you need?")
        if pick == 1 then
            say("Light. Water. A doctor. Patience, mainly.")
        elseif pick == 2 then
            say("I run the board. The board runs the rest.")
        elseif pick == 3 then
            say("Parts. Rats. Forty years of nobody taking the bins out.")
        else
            break
        end
    end
    say("Gate lamp. Eight steel, six coil of cable.")
    say("Wrecks on the causeway for steel. Wire's inside, east side. Coil it at the bench.")
    if not owns("item.pry_bar") and exchange({ give = { ["item.pry_bar"] = 1 } }) then
        say("Take this bar. I want it back. I won't get it back.")
    end
    say("Sutter's by the fire. Eat before you go, not after.")
    footing.set(Stage.footing.asked)
end

local function asked()
    say(`Eight and six. You've done {get("var.footing_lamp_steel")} and {get("var.footing_lamp_coil")}.`)
    local pick = options("Where's steel?", "Where's wire?", "I lost the bar.", "Back to it.")
    if pick == 1 then
        say("The causeway. Quiet. Thin. There's more inside, by the fountain, and it's guarded.")
    elseif pick == 2 then
        say("East arcade shutters. Three wire to a coil. The rats are free.")
    elseif pick == 3 then
        lost_the_bar()
    end
end

local function lamp()
    say("A lamp. I'd forgotten what my handwriting looks like after dark.")
    local pick = options("What's next?", "Cell packs?", "Charge cell?", "I lost the bar.")
    if pick == 1 then
        say("Three lines, any order. Cells are behind the door you couldn't open yesterday.")
    elseif pick == 2 then
        say("Three spent cells, at the bench. Two packs.")
    elseif pick == 3 then
        say("One cell, two wire. Same bench. Don't lick it.")
    else
        lost_the_bar()
    end
end

local function lights()
    say("Lights. Done. I had a line ready and everything. Water next.")
    local pick = options("Pipe?", "Motors?", "I lost the bar.")
    if pick == 1 then
        say("Six lengths. Two steel each, at the bench. The pump hall is full of steel.")
    elseif pick == 2 then
        say("Two. They're walking around in there, sweeping. They object to leaving.")
    else
        lost_the_bar()
    end
end

local function water()
    say("There's a queue at the tap. A queue. I nearly wept. Now a clinic.")
    local pick = options("Beds?", "The machine?", "Broth?", "I lost the bar.")
    if pick == 1 then
        say("Four rags. The rats have them. Try not to bring the rat.")
    elseif pick == 2 then
        say("Med cases, from the pharmacy cabinets behind the east arcade. Four. The seal matters less than the count.")
    elseif pick == 3 then
        say("Six fish, cooked. Sutter has opinions about broth.")
    else
        lost_the_bar()
    end
end

footing.on_talk("npc.footing_reeve", {
    [Stage.footing.not_started] = meet,
    [Stage.footing.asked] = asked,
    [Stage.footing.lamp] = lamp,
    [Stage.footing.lights] = lights,
    [Stage.footing.water] = water,
}, function()
    say("Two people slept indoors and complained about it. Lovely.")
end)

on_npc("npc.footing_sutter", "Talk to", function()
    if var("var.footing_sutter") == 0 then
        if exchange({ give = { ["item.hand_line"] = 1, ["item.ration_bar"] = 2 } }) then
            set_var("var.footing_sutter", 1)
            say("Look at you, all elbows. Here. A line, and something to chew.")
        else
            say("Look at you, all elbows and no pockets. Make some room and come back.")
        end
        say("Fish in the basin, off the causeway. Cook on my fire. You'll burn a few. I did.")
        return
    end
    if footing.get() >= Stage.footing.clinic then
        say("Took broth up. One of them asked for salt. Recovering.")
    elseif get("var.footing_pumps") > 0 then
        say("Washed my apron. It's a different colour. Who knew.")
    elseif get("var.footing_kitchen") > 0 then
        say("Sit down. No, you can't, there's one stool.")
    elseif footing.get() >= Stage.footing.lamp then
        say("Saw the gate from here. Cried into the pot. Improved it.")
    else
        say("Has Reeve given you the face yet?")
    end
    local pick = options("Any advice?", "I lost the line.", "I'll let you stir.")
    if pick == 1 then
        say("Eat when you're hurt, love, not when you're dead. And five fish means cooked. Raw is just a promise.")
    elseif pick == 2 then
        if lend("item.hand_line", 5) then
            say("It'll be in the basin with the others. Here.")
        else
            say("You've got one, or the price of one.")
        end
    end
end)
