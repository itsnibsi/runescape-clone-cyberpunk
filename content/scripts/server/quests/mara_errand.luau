-- Mara's errand: a plank for the bottom crate, then a question about the count.
-- var.mara_errand: 0 not asked, 1 asked, 2 plank handed over and the question open, 3 done.

local function question()
    say("Ostrik wants to hear forty-two. You're passing. What's the number?")
    local told = if options("Forty-one.", "Forty-two.") == 1 then 41 else 42
    set_var("var.mara_told", told)
    set_var("var.mara_errand", 3)
    if told == 41 then
        say("Good. Somebody should.")
    else
        say("Hm. Ostrik will sleep, at least.")
    end
end

local function offer()
    say("Forty-one. It was forty-one yesterday.")
    while true do
        local pick = options("Forty-one what?", "Need a hand?", "I'll leave you to it.")
        if pick == 1 then
            say("Crates. Paid for. Not collected.")
        elseif pick == 2 then
            set_var("var.mara_errand", 1)
            say("Bottom one's sitting in a puddle. Find me a plank.")
            return
        else
            say("Most do.")
            return
        end
    end
end

local function collect()
    if not exchange({ take = { ["item.plank"] = 1 }, give = { ["item.scrip"] = 10 } }) then
        say("A plank. Long, flat, not already under something.")
        return
    end
    set_var("var.mara_errand", 2)
    message("You hand over the plank. Mara counts out 10 Scrip.")
    say("There. Paid, against the cargo. Like the rest of us.")
    question()
end

on_npc("npc.dockhand_mara", "Talk to", function()
    local errand = var("var.mara_errand")
    if errand == 0 then
        offer()
    elseif errand == 1 then
        collect()
    elseif errand == 2 then
        question()
    elseif var("var.mara_told") == 41 then
        say("Forty-one. Ostrik's stopped asking me.")
    else
        say("Forty-one. Ostrik says forty-two. I let it stand.")
    end
end)
