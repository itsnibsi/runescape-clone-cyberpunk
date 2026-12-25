-- Dr. Lask sells the refit grip brace. Working text: how they talk is still to be settled.

local PRICE = 250

local function pitch()
    say("Arm brace. Refitted. It takes the shake out, so you hit what you swing at.")
    if options("Buy it. (250 scrip)", "Not today.") == 2 then
        say("Boil it first. Whatever it is.")
        return
    end
    if not exchange({ take = { ["item.scrip"] = PRICE }, give = { ["item.grip_brace"] = 1 } }) then
        say("Two hundred and fifty. Come back with it.")
        return
    end
    say("Yours. Put it on before the shake remembers you.")
end

on_npc("npc.clinic_medic", "Talk to", function()
    if has("item.grip_brace", 1, "container.equipment") then
        say("Still tight. Good. That's most of the test.")
    elseif has("item.grip_brace") then
        say("You've got the brace. Wear it on your hands, like it was made to be. It wasn't, but still.")
    else
        pitch()
    end
end)
