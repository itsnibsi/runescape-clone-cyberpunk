--!strict
-- The maths of a fight, as plain functions. The engine decides who fights whom and when a swing is due; everything
-- that says how likely a blow is to land and how hard it hits is here, and reads the numbers of both sides with
-- `combat_stat` (levels, what gear or kind adds). `swing.luau` binds it to the `swing` event.

local Combat = {}

local function roll(level: number, bonus: number): number
    return (level + 8) * (bonus + 64)
end

-- The chance in thousandths that a swing lands, from the attacker's accuracy against the defender's armour.
function Combat.hit_chance(attack_level: number, accuracy: number, defence_level: number, armour: number): number
    local attack, defence = roll(attack_level, accuracy), roll(defence_level, armour)
    local chance
    if attack > defence then
        chance = 1000 - 1000 * (defence + 2) // (2 * (attack + 1))
    else
        chance = 1000 * attack // (2 * (defence + 1))
    end
    return math.clamp(chance, 0, 1000)
end

-- The largest hit from this Strength level and weapon damage.
function Combat.max_hit(strength_level: number, weapon_damage: number): number
    return math.max(1, (strength_level + 8) * (weapon_damage + 64) // 64)
end

-- One blow from `attacker` at `target`: `power` percent of the largest ordinary hit, `bonus` added to its accuracy.
-- Whether it landed. A sure hit lands whatever the dice say and takes at least one off the bottom of the range.
-- The chance is always rolled, so that what follows draws the same numbers either way.
function Combat.blow(attacker: any, target: any, power: number, bonus: number): boolean
    local permille = Combat.hit_chance(
        combat_stat(attacker, "attack"),
        combat_stat(attacker, "accuracy") + bonus,
        combat_stat(target, "defence"),
        combat_stat(target, "armour")
    )
    permille = math.min(1000, permille * (100 + combat_stat(attacker, "boost")) // 100)
    local sure = take_sure()
    local landed = chance(permille) or sure
    if not landed then
        hp.strike(target, 0, "miss")
        return false
    end
    local most = Combat.max_hit(combat_stat(attacker, "strength"), combat_stat(attacker, "damage")) * power // 100
    local least = if sure and most > 0 then 1 else 0
    hp.strike(target, random(least, most), if sure then "sure" else "hit")
    return true
end

return Combat
