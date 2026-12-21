-- Street tech anyone can use (working text). Which notice or advert shows depends on where the thing stands.

on_object("object.terminal", "Read", function(event)
    local object = event.target
    if object.x < 96 then
        message(
            "BRAKEMAN'S CROSS NOTICES. Bank: the ticket office, west of the square. Goods: Bel's stall, north of it."
        )
        message(
            "Salvage in the yard, south of the square. Fish off the canal bank. Dogs north of the rails: do not feed."
        )
    elseif object.x < 256 then
        message("LINE WORKS. East: the cokeworks. A manhole by the wagons goes down to the old marshalling yard.")
        message("Something down there is still shunting. Stay off the rails.")
    elseif object.x < 384 then
        message(
            "ROAD AUTHORITY. The highway is closed. It has been closed for some years. Thank you for your patience."
        )
        message("Scavengers work the wrecks. Pleasant Acres lies east.")
    else
        message("PLEASANT ACRES RESIDENTS' CHANNEL. Visitors are welcome and recorded.")
        message("Commissary by the gate. The clubhouse archive is upstairs. The road ends at the river.")
    end
end)

on_object("object.vending_machine", "Buy", function()
    if not has("item.scrip", 8) then
        message("RATION BAR, 8 SCRIP. The machine waits, without judgement it can prove.")
    elseif exchange({ take = { ["item.scrip"] = 8 }, give = { ["item.ration_bar"] = 1 } }) then
        message("It thinks about it, then drops a ration bar.")
    else
        message("Your hands are full. The machine keeps its bar.")
    end
end)

on_object("object.ad_screen", "Watch", function(event)
    local object = event.target
    if object.x < 96 then
        message('"THE CITY IS HIRING. Lodging provided. Lodging deducted."')
    elseif object.x < 384 then
        message('"Tired? There\'s an implant for that. Ask your employer, who owns it."')
    else
        message('"PLEASANT ACRES: a gated future, today." The gate in the picture works.')
    end
end)
