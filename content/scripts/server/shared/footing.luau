--!strict
-- What the Dead Tower's town needs, line by line. Used by `quests/footing.luau`; numbers and reasons:
-- `docs/world/tower/content.md`.

export type Need = { item: ItemKey, count: number, so_far: string }
export type Line = {
    -- 1 once the line is struck out.
    done: string,
    -- The stage of `var.footing_stage` at which the board asks for it.
    stage: number,
    title: string,
    needs: { Need },
    -- Said when it is finished: what the player can go and look at.
    result: string,
    xp: { [string]: number }?,
}

local Footing = {}

Footing.LINES = {
    {
        done = "var.footing_lamp",
        stage = 1,
        title = "GATE LAMP. So we can see who's coming.",
        needs = {
            { item = "item.scrap_steel", count = 8, so_far = "var.footing_lamp_steel" },
            { item = "item.cable_coil", count = 6, so_far = "var.footing_lamp_coil" },
        },
        result = "The lamps at the tower gate come on. Inside, somebody has unbarred the cell room.",
        xp = { ["stat.salvaging"] = 60, ["stat.fabrication"] = 90 },
    },
    {
        done = "var.footing_street",
        stage = 2,
        title = "STREET. So nobody else finds the ditch.",
        needs = { { item = "item.cell_pack", count = 2, so_far = "var.footing_street_count" } },
        result = "Lamp Street lights up, end to end.",
    },
    {
        done = "var.footing_kitchen",
        stage = 2,
        title = "KITCHEN. Cooked. Sutter says five, and means eight.",
        needs = { { item = "item.cooked_canal_fish", count = 5, so_far = "var.footing_kitchen_count" } },
        result = "Sutter has a kitchen, and already a queue.",
        xp = { ["stat.cooking"] = 30 },
    },
    {
        done = "var.footing_band",
        stage = 2,
        title = "THE TOWER. Just to see.",
        needs = { { item = "item.charge_cell", count = 1, so_far = "var.footing_band_count" } },
        result = "High on the tower, one band of windows comes on.",
    },
    {
        done = "var.footing_tank",
        stage = 3,
        title = "WATER: TANK. Legs first.",
        needs = { { item = "item.pipe_length", count = 6, so_far = "var.footing_tank_count" } },
        result = "The tank stands up at the south end.",
    },
    {
        done = "var.footing_pumps",
        stage = 3,
        title = "WATER: PUMPS. The motors are upstairs, sweeping. Sorry.",
        needs = { { item = "item.servo_motor", count = 2, so_far = "var.footing_pumps_count" } },
        result = "The pumps thump. The shut shack has a light in it, and there is washing out.",
    },
    {
        done = "var.footing_beds",
        stage = 4,
        title = "CLINIC: BEDS. Clean is a direction.",
        needs = { { item = "item.rag", count = 4, so_far = "var.footing_beds_count" } },
        result = "Four beds, made. The pharmacy smells like soap and rust.",
    },
    {
        done = "var.footing_machine",
        stage = 4,
        title = "CLINIC: MACHINE. The one that works.",
        needs = { { item = "item.med_case", count = 4, so_far = "var.footing_machine_count" } },
        result = "The machine hums. That is the main thing.",
    },
    {
        done = "var.footing_broth",
        stage = 4,
        title = "CLINIC: MEALS. Patients stay if fed.",
        needs = { { item = "item.cooked_canal_fish", count = 6, so_far = "var.footing_broth_count" } },
        result = "Two patients stay. Sutter takes the credit.",
        xp = { ["stat.cooking"] = 30 },
    },
} :: { Line }

return Footing
