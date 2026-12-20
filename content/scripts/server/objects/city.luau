-- The City's street tech (working text).

on_object("object.city_terminal", "Read", function()
    message("CITY AUTHORITY. Residency queries are answered in the order they are lost.")
    message("Bank: east end of Founders Road, by the head office. Clinic: beside it. Market: under the viaduct, west.")
end)

on_object("object.city_vending", "Buy", function()
    if not has("item.scrip", 8) then
        message("RATION BAR, 8 SCRIP. City prices are the same as everywhere, which the machine resents.")
    elseif exchange({ take = { ["item.scrip"] = 8 }, give = { ["item.ration_bar"] = 1 } }) then
        message("It drops a ration bar and thanks a different customer.")
    else
        message("Your hands are full. The machine keeps its bar.")
    end
end)
