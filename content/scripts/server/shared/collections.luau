--!strict
-- The collectors' sets (`npcs/collectors.luau`): what is in each, and what it pays in finder's chits. A piece pays as it is
-- handed in; the last one also pays the set's bonus and Excavation XP, and the set starts again.

export type Set = {
    name: string,
    -- Var with one bit for each piece handed in (the first piece is 1, the second 2, then 4 ...). Do not reorder pieces.
    pieces_var: "var.set_counter" | "var.set_office" | "var.set_machines" | "var.set_everything",
    pieces: { { item: ItemKey, chits: number } },
    bonus: number,
    xp: number,
}

local Collections = {}

local HANDSET = { item = "item.working_handset" :: ItemKey, chits = 1 }
local PRINTER = { item = "item.working_ticket_printer" :: ItemKey, chits = 1 }
local READER = { item = "item.working_badge_reader" :: ItemKey, chits = 2 }
local PLATE = { item = "item.polished_name_plate" :: ItemKey, chits = 2 }
local CORE = { item = "item.restored_memory_core" :: ItemKey, chits = 5 }
local FAN = { item = "item.running_cooling_fan" :: ItemKey, chits = 5 }

Collections.COUNTER = {
    name = "Closing Time",
    pieces_var = "var.set_counter",
    pieces = { HANDSET, PRINTER },
    bonus = 3,
    xp = 60,
} :: Set

Collections.OFFICE = {
    name = "Head Office",
    pieces_var = "var.set_office",
    pieces = { READER, PLATE },
    bonus = 6,
    xp = 150,
} :: Set

Collections.MACHINES = {
    name = "Still Running",
    pieces_var = "var.set_machines",
    pieces = { CORE, FAN },
    bonus = 15,
    xp = 500,
} :: Set

Collections.EVERYTHING = {
    name = "One of Everything",
    pieces_var = "var.set_everything",
    pieces = { HANDSET, PRINTER, READER, PLATE, CORE, FAN },
    bonus = 25,
    xp = 700,
} :: Set

-- Whether the piece at `index` is in, by the set's bits.
function Collections.is_in(bits: number, index: number): boolean
    return bit32.btest(bits, bit32.lshift(1, index - 1))
end

function Collections.with(bits: number, index: number): number
    return bit32.bor(bits, bit32.lshift(1, index - 1))
end

function Collections.count_in(set: Set, bits: number): number
    local count = 0
    for index in set.pieces do
        if Collections.is_in(bits, index) then
            count += 1
        end
    end
    return count
end

return Collections
