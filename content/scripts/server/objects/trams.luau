--!strict
-- Anything with a "Departures" option is a tram stop's board: it shows where the line goes from there.
on_object("*", "Departures", function()
    open_departures()
end)
