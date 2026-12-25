-- Dr. Lask fits implants. Working text: how they talk is still to be settled.

local PRICE = 250

local function fit()
    if fit_implant("item.grip_brace") then
        message("Dr. Lask straps the brace down and tightens something that should not be that tight.")
        say("There. Make a fist. Good. That's most of the test.")
    else
        say("Not with what you've already got in there.")
    end
end

local function pitch()
    say("Arm brace. Refitted. It takes the shake out, so you hit what you swing at.")
    if options("Fit me. (250 scrip)", "Not today.") == 2 then
        say("Boil it first. Whatever it is.")
        return
    end
    if not exchange({ take = { ["item.scrip"] = PRICE }, give = { ["item.grip_brace"] = 1 } }) then
        say("Two hundred and fifty, and a free hand to hold it. Come back with both.")
        return
    end
    fit()
end

on_npc("npc.clinic_medic", "Talk to", function()
    if has("item.grip_brace", 1, "container.implants") then
        if options("Take it out.", "Never mind.") == 1 then
            if remove_implant("item.grip_brace") then
                say("Out. Keep the arm still for a bit. Or don't, I'm not your mother.")
            else
                say("Make room for it first. I'm not carrying it around for you.")
            end
        else
            say("Out of gauze. Don't tell anyone.")
        end
    elseif has("item.grip_brace") then
        if options("Fit the brace.", "Never mind.") == 1 then
            fit()
        else
            say("If it still bends, it isn't broken.")
        end
    else
        pitch()
    end
end)
