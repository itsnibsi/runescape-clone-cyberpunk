-- The level crossing (working text). Marjorie fines you; appealing sends you to the archive upstairs in the clubhouse,
-- the archive to the rail yard, and the deed the Shunter carries comes back to Marjorie, or doesn't.
-- Stages: Stage.crossing.* (not_started, fined, appealing, deed_traced, handed_over, kept, fine_paid).

local Quest = require("../shared/quest")
local crossing_quest = Quest.bind("var.crossing")

local function appeal()
    crossing_quest.set(Stage.crossing.appealing)
    say("Appeals require precedent. The archive is upstairs in the clubhouse.")
    say("Find the deed to the crossing. If we own it, you owe. We own it. Obviously.")
end

local function decide()
    local pick = options("Pay it. (25 Scrip)", "Appeal.", "Later.")
    if pick == 1 then
        local take = { ["item.scrip"] = 25 }
        if has("item.violation_notice") then
            take["item.violation_notice"] = 1
        end
        if not exchange({ take = take }) then
            say("Twenty-five. We don't do instalments. We did, once.")
            return
        end
        crossing_quest.set(Stage.crossing.fine_paid)
        say("Paid in full. Your compliance is noted.")
    elseif pick == 2 then
        appeal()
    else
        say("The notice keeps. It's very patient.")
    end
end

local function settle()
    say("That's the deed. Tea ring and all.")
    say("It says the crossing is the junction's. I propose it doesn't.")
    local pick = options("Hand it over.", "It stays with the junction.")
    local take = {}
    if has("item.violation_notice") then
        take["item.violation_notice"] = 1
    end
    if pick == 1 then
        take["item.crossing_deed"] = 1
        if not exchange({ take = take, give = { ["item.scrip"] = 120 } }) then
            say("Make some room. The finder's fee is largely coins.")
            return
        end
        crossing_quest.set(Stage.crossing.handed_over)
        message("Marjorie files the deed somewhere final and pays you 120 Scrip.")
        say("Your notice is withdrawn. Don't tell the committee.")
    else
        exchange({ take = take })
        crossing_quest.set(Stage.crossing.kept)
        say("Then there will be a meeting. A long one.")
    end
end

on_npc("npc.acres_chair", "Talk to", function()
    local crossing = crossing_quest.get()
    if crossing == Stage.crossing.not_started then
        say("You walked on the lawn. It's been recorded.")
        if not exchange({ give = { ["item.violation_notice"] = 1 } }) then
            say("Your hands are full. Come back when you can be served.")
            return
        end
        crossing_quest.set(Stage.crossing.fined)
        decide()
    elseif crossing == Stage.crossing.fined then
        say("Your notice is outstanding. In the bad sense.")
        decide()
    elseif crossing == Stage.crossing.fine_paid then
        say("Paid up. A model visitor, provisionally.")
        if options("Contest it anyway.", "Good.") == 1 then
            appeal()
        end
    elseif
        (crossing == Stage.crossing.appealing or crossing == Stage.crossing.deed_traced) and has("item.crossing_deed")
    then
        settle()
    elseif crossing == Stage.crossing.appealing then
        say("The archive. Upstairs. Don't rearrange anything.")
    elseif crossing == Stage.crossing.deed_traced then
        say("Signed out to the marshalling yard? Then fetch it. The yard's machine never filed leave.")
    elseif crossing == Stage.crossing.handed_over then
        say("The crossing is maintained to standard. Ours.")
    else
        say("Item one: the junction. Items two to nine: also the junction.")
    end
end)

on_object("object.filing_cabinet", "Search", function()
    local crossing = crossing_quest.get()
    if crossing == Stage.crossing.deed_traced then
        message("The card says: the marshalling yard, under the embankment west of the cokeworks.")
    elseif crossing ~= Stage.crossing.appealing then
        message("Violation notices, filed by lawn.")
    elseif level_of("stat.salvaging") < 5 then
        message("The drawer marked CROSSING is jammed. Prying it open needs Salvaging 5.")
    else
        crossing_quest.set(Stage.crossing.deed_traced)
        message(
            "You ease the drawer off its runner. The deed was signed out to the marshalling yard and never returned."
        )
        message("The yard is under the embankment, west of the cokeworks. Look for a manhole.")
    end
end)
