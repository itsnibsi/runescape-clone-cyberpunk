--!strict
-- What a player's blows teach: XP in the style's skills (shared out, the odd points moving round) and a third more
-- in Constitution. A ranged weapon always trains Ranged.
local Combat = require("../shared/combat")

on_event("deal:player", function(e: DealEvent)
    local style, constitution = Combat.xp_for_damage(e.amount)
    local trained: { string } = { "stat.ranged" }
    if combat_stat(e.actor.id, "range") == 0 then
        trained = Combat.style_skills(e.actor:var("var.combat_style"))
    end
    local parts = #trained
    local first = e.tick % parts
    for index, skill in trained do
        local part = Combat.share(style, parts, first, index - 1)
        if part > 0 then
            add_xp(skill :: any, part)
        end
    end
    add_xp("stat.constitution", constitution)
end)
