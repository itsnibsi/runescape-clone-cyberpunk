--!strict
-- What an ability does for whoever uses it. Its numbers are in `content/data/abilities.toml`; its blows, bleed and stun are
-- in `attack.luau`.
on_event("ability:player", function(e: AbilityEvent)
    local percent = ability(e.option, "guard_percent")
    if percent > 0 then
        guard(percent, ability(e.option, "guard_beats"))
    end
    local heal = hp.max(e.actor.id) * ability(e.option, "heal") // 100
    if heal > 0 then
        hp.heal(e.actor.id, heal)
    end
    local beats = ability(e.option, "sure")
    if beats > 0 then
        sure(beats)
    end
end)
