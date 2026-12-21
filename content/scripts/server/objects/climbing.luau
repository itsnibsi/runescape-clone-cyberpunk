-- Ladders, hatches, manholes and stairs. One handler per kind, measured from where each one stands, so placing a new
-- ladder needs no script. Pairs line up across levels: a hatch above a ladder (same tile, same turn), and the top of a
-- staircase over its foot (same anchor, same turn).

-- The way a thing faces, by quarter turns: unturned, it climbs towards the north.
local AHEAD = { [0] = { 0, 1 }, [1] = { -1, 0 }, [2] = { 0, -1 }, [3] = { 1, 0 } }

-- The tile `steps` ahead of the anchor (negative: behind it).
local function ahead(object: Placed, steps: number)
    local d = AHEAD[object.rot]
    return object.x + d[1] * steps, object.y + d[2] * steps
end

-- Its length along the way it faces, before turning.
local function run_of(object: Placed): number
    if object.rot % 2 == 0 then
        return object.length
    end
    return object.width
end

local function go(x, y, level, done)
    if move_to(x, y, level) then
        message(done)
    else
        message("The way is blocked.")
    end
end

-- Ladders: you stand in front of one, and come out in front of the one at the other end.
on_object("object.ladder_up", "Climb-up", function(event)
    local object = event.target
    local x, y = ahead(object, -1)
    go(x, y, object.level + 1, "You climb up the ladder.")
end)

on_object("object.ladder_down", "Climb-down", function(event)
    local object = event.target
    local x, y = ahead(object, -1)
    go(x, y, object.level - 1, "You climb down into the dark.")
end)

on_object("object.manhole", "Climb-down", function(event)
    local object = event.target
    local x, y = ahead(object, -1)
    go(x, y, object.level - 1, "You climb down. It smells exactly as expected.")
end)

-- Stairs: up from the foot, out past the top; down from the top, out at the foot.
on_object("object.stairs_up", "Climb-up", function(event)
    local object = event.target
    local x, y = ahead(object, run_of(object))
    go(x, y, object.level + 1, "You climb the stairs.")
end)

on_object("object.stairs_down", "Climb-down", function(event)
    local object = event.target
    local x, y = ahead(object, -1)
    go(x, y, object.level - 1, "You go down the stairs.")
end)
