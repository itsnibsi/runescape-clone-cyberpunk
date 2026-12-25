--!strict
-- Doors to places each group has to itself (`content/instances.toml`). The same door lets you out.
local FULL = "Five are in there already. The lift is particular about weight."
local SHUT = "The button blinks. You are ninth in the queue."

on_object("object.tower_core_door", "Open", function()
    if leave_instance() then
        message("The door lets you out, and shuts.")
        return
    end
    local answer = enter_instance("instance.lift_shaft")
    if answer == "ok" then
        message("The door opens for as long as it takes. Something in the shaft says: please wait to be seen to.")
    elseif answer == "full" then
        message(FULL)
    else
        message(SHUT)
    end
end)
