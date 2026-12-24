--!strict
-- Being knocked out: what is lost, what it costs and what you are told. The engine then wakes you at the nearest clinic
-- with full hit points; everything done here is saved with that in one step.
local Combat = require("../shared/combat")

-- How long the cache waits, in ticks spent in the world: fifteen minutes.
local CACHE_TICKS = 9000
-- What being patched up costs for each combat level, out of the bank. Never more than is in it.
local BILL_PER_LEVEL = 5

on_event("death:player", function(e: DeathEvent)
    e.actor:message("You black out. You wake at the clinic.")
    if drop_pack(CACHE_TICKS) then
        e.actor:message("Your things are in a recovery cache where you fell. You have fifteen minutes.")
    end
    local level = Combat.combat_level(
        level_of("stat.attack"),
        level_of("stat.strength"),
        level_of("stat.defence"),
        level_of("stat.constitution"),
        level_of("stat.ranged")
    )
    local paid = bill(BILL_PER_LEVEL * level, "item.scrip")
    if paid > 0 then
        e.actor:message("The clinic has billed you " .. paid .. " Scrip.")
    end
end)
