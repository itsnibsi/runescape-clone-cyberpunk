-- Dr. Lask fits implants. Working text: how they talk is still to be settled.

local PRICE = 250
local RECHARGE = 40

local function recharge_for_pay()
    if charge() >= 100 then
        say("It's full. I don't charge to look.")
    elseif exchange({ take = { ["item.scrip"] = RECHARGE }, give = {} }) then
        recharge()
        message("Dr. Lask clips two leads to the brace. It ticks, then hums.")
    else
        say("Forty scrip. Power isn't free, whatever the posters said.")
    end
end

local function fit()
    if fit_implant("item.grip_brace") then
        message("Dr. Lask straps the brace down and tightens something that should not be that tight.")
        say("There. Make a fist. Good. That's most of the test.")
        message("Clamp is in your ability book.")
    else
        say("Not with what you've already got in there.")
    end
end

local function pitch()
    say("Arm brace. Refitted. It steadies your hand, and it'll lock your grip if you ask.")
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
        local pick = options("Charge the brace. (40 scrip)", "Take it out.", "Never mind.")
        if pick == 1 then
            recharge_for_pay()
        elseif pick == 2 then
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
