-- The Line drones: a pod at each station takes you to another along the rail, at three times a run, for free.
-- To add a station: a drone def in `objects.toml`, a placement on the track, and a line in STATIONS.
-- The ride menu is a dialogue choice, so it holds a handful of stations; a list panel replaces it past that.

local STATIONS = {
    { "object.drone_junction", "The junction" },
    { "object.drone_cokeworks", "The cokeworks" },
    { "object.drone_acres", "Pleasant Acres" },
}

for _, here in ipairs(STATIONS) do
    on_object(here[1], "Ride", function(player, object)
        local keys, labels = {}, {}
        for _, station in ipairs(STATIONS) do
            if station[1] ~= here[1] then
                table.insert(keys, station[1])
                table.insert(labels, station[2])
            end
        end
        table.insert(labels, "Stay here.")
        local pick = options(table.unpack(labels))
        if pick > #keys then
            return
        end
        if move_to(object.x, object.y, object.level) and ride(keys[pick]) then
            message("The drone pulls out. The rail runs under you, faster than anyone should trust it.")
        end
    end)
end
