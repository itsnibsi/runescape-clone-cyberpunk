-- "The light up the line" (working text), and the handcar it gives. The watcher has seen a lamp up the line; the
-- handcar on the platform siding needs a relay contact (Fabrication 10) to run. A wreck across the line east of the
-- cokeworks stops it until it is cut clear (Salvaging 20).
-- var.handcar: 0 not met, 1 asked for a relay contact, 2 the handcar runs. var.line_cleared: 0 wreck, 1 cut clear.

local SALVAGING_NEEDED = 20

on_npc("npc.signal_watcher", "Talk to", function()
    local state = var("var.handcar")
    if state == 0 then
        say("There was a light. Up the line. Moving, and nobody's moved up there in years.")
        say("The maintenance handcar on the siding is seized. It wants a relay contact.")
        say("Spring steel and wire, bent right. A bench would do it. You have a bench?")
        set_var("var.handcar", 1)
    elseif state == 1 then
        if has("item.relay_contact") then
            say("That's a contact. Clip it into the handcar. I'll watch for the light.")
        else
            say("A relay contact. Spring steel, two lengths of wire, a workbench and a steady hand.")
        end
    else
        say("It runs? Then it was never a ghost. I'd like that to be true for longer.")
    end
end)

on_object("object.handcar", "Board", function(player, object)
    local state = var("var.handcar")
    if state == 0 then
        message("A maintenance handcar, seized solid. The watcher keeps looking at it.")
        return
    elseif state == 1 then
        if not exchange({ take = { ["item.relay_contact"] = 1 } }) then
            message("The pump is dead. It wants a relay contact.")
            return
        end
        set_var("var.handcar", 2)
        message("You clip the relay contact into the handcar. The lamp flickers on and decides to stay.")
    end
    if move_to(object.x, object.y, object.level) and board() then
        message("You take the handle. Anywhere along the track is now somewhere to go.")
    else
        message("You can't get on from here.")
    end
end)

on_object("object.line_wreck", "Cut clear", function()
    if var("var.line_cleared") ~= 0 then
        message("You've already cut this clear.")
    elseif level_of("salvaging") < SALVAGING_NEEDED then
        message("The wreck is welded by rust and weight. Cutting it clear needs Salvaging " .. SALVAGING_NEEDED .. ".")
    elseif not has("item.pry_bar") then
        message("You need a pry bar to lever the wreck apart.")
    else
        set_var("var.line_cleared", 1)
        message("You work the pry bar into the wreck, and the line east comes free with a groan.")
    end
end)
