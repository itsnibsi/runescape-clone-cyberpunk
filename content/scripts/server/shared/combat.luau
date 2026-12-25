--!strict
-- The maths of a fight, as plain functions. The engine decides who fights whom and when an attack is due; everything
-- that says how likely a blow is to land and how hard it hits is here, and reads the numbers of both sides with
-- `combat_stat` (levels, what gear or kind adds). `attack.luau` binds it to the `attack` event.

local Combat = {}

-- What a blow on one that is open does, in percent of the same blow otherwise.
local OPEN_POWER = 150

local function roll(level: number, bonus: number): number
    return (level + 8) * (bonus + 64)
end

-- The chance in thousandths that an attack lands, from the attacker's accuracy against the defender's armour.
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
-- One that is open (reeling after a good answer) is always hit, half as hard again; a sure hit is kept for later.
-- The chance is always rolled, so that what follows draws the same numbers either way.
function Combat.blow(attacker: any, target: any, power: number, bonus: number): boolean
    local permille = Combat.hit_chance(
        combat_stat(attacker, "attack"),
        combat_stat(attacker, "accuracy") + bonus,
        combat_stat(target, "defence"),
        combat_stat(target, "armour")
    )
    permille = math.min(1000, permille * (100 + combat_stat(attacker, "boost")) // 100)
    local open = combat_stat(target, "open") > 0
    local sure = not open and take_sure()
    local landed = chance(permille) or sure or open
    if not landed then
        hp.strike(target, 0, "miss")
        return false
    end
    local most = Combat.max_hit(combat_stat(attacker, "strength"), combat_stat(attacker, "damage")) * power // 100
    if open then
        most = most * OPEN_POWER // 100
    end
    local least = if (sure or open) and most > 0 then 1 else 0
    hp.strike(target, random(least, most), if sure then "sure" else "hit")
    return true
end

-- A blow that was shown first and not stepped away from: it always lands, for at least half of what it can do.
function Combat.heavy(attacker: any, target: any, power: number)
    local most = Combat.max_hit(combat_stat(attacker, "strength"), combat_stat(attacker, "damage")) * power // 100
    hp.strike(target, random((most + 1) // 2, most), "hit")
end

-- An ability, named by an attack's `option`: each of its blows in turn (a gun spends a shot on each), then, if one landed
-- and left the target standing, its bleed and its stun.
function Combat.ability(attacker: any, target: any, option: string)
    local landed = false
    for i = 1, ability(option, "hits") do
        if
            take_shot(target) and Combat.blow(attacker, target, ability(option, "hit", i), ability(option, "accuracy"))
        then
            landed = true
        end
    end
    if not landed or hp.get(target) == 0 then
        return
    end
    local percent = ability(option, "bleed_percent")
    if percent > 0 then
        local most = Combat.max_hit(combat_stat(attacker, "strength"), combat_stat(attacker, "damage"))
        afflict(target, "bleed", most * percent // 100, ability(option, "bleed_beats"))
    end
    local stun = ability(option, "stun")
    if stun > 0 then
        afflict(target, "stun", stun)
    end
end

-- XP for damage dealt, rounded to the nearest point: the share for the style, and Constitution's third more.
function Combat.xp_for_damage(damage: number): (number, number)
    local tenths = damage * 4
    return (tenths + 5) // 10, (tenths * 133 + 500) // 1000
end

-- What a style trains and what it adds while it is chosen: levels, beats off the time between attacks, tiles of reach.
type Style = {
    trains: { string },
    attack: number?,
    strength: number?,
    defence: number?,
    faster: number?,
    further: number?,
}

-- By the style's number. Accurate, Aggressive, Defensive, Controlled.
local STYLES: { Style } = {
    { trains = { "stat.attack" }, attack = 3 },
    { trains = { "stat.strength" }, strength = 3 },
    { trains = { "stat.defence" }, defence = 3 },
    { trains = { "stat.attack", "stat.strength", "stat.defence" }, attack = 1, strength = 1, defence = 1 },
}
-- With a gun: Accurate (Ranged is its `attack`, for aim and for harm), Rapid, Long range.
local GUN_STYLES: { Style } = {
    { trains = { "stat.ranged" }, attack = 3 },
    { trains = { "stat.ranged" }, faster = 1 },
    { trains = { "stat.ranged", "stat.defence" }, defence = 3, further = 2 },
}

-- A number that is no style of the weapon's is the first.
local function style_of(style: number, range: number): Style
    local styles = if range > 0 then GUN_STYLES else STYLES
    return styles[style + 1] or styles[1]
end

function Combat.style_skills(style: number, range: number): { string }
    return style_of(style, range).trains
end

-- What a style adds, asked by number: 0 Attack (Ranged with a gun), 1 Strength, 2 Defence, 3 beats faster, 4 tiles further.
function Combat.style_bonus(style: number, range: number, what: number): number
    local s = style_of(style, range)
    local adds = { s.attack or 0, s.strength or 0, s.defence or 0, s.faster or 0, s.further or 0 }
    return adds[what + 1] or 0
end

-- `total` cut into `parts` shares that differ by one at most; the odd points start at share `first` (0-based).
function Combat.share(total: number, parts: number, first: number, index: number): number
    local odd = if (index + parts - first % parts) % parts < total % parts then 1 else 0
    return total // parts + odd
end

-- One number for how dangerous a fighter is, from levels attack, strength, defence, constitution and ranged.
function Combat.combat_level(
    attack: number,
    strength: number,
    defence: number,
    constitution: number,
    ranged: number
): number
    local guard = defence + constitution
    local blows = math.max(attack + strength, 2 * ranged)
    return (guard * 250 + blows * 325) // 1000
end

-- How far from where it fell a fighter may be, and how much of its health they must have taken, for a kill to be theirs too.
local CREDIT_TILES = 32
local CREDIT_PERCENT = 2

-- Whether a kill by their group counts for somebody: 1 or 0. A tap from the doorway does not.
function Combat.kill_credit(dealt: number, health: number, tiles: number): number
    return if tiles <= CREDIT_TILES and dealt * 100 >= health * CREDIT_PERCENT then 1 else 0
end

return Combat
