//! The maths of a fight, pure so it can be tested to the number. The world supplies the dice.

use crate::skills::Skill;
use crate::xp::level_for_xp;

/// Constitution level of a new character.
pub const START_CONSTITUTION: u8 = 10;
/// Health per Constitution level.
pub const HEALTH_PER_LEVEL: u32 = 10;
/// XP in the chosen style for every `HEALTH_PER_LEVEL` points of damage dealt (4 for each hit point).
pub const COMBAT_XP_PER_HIT_POINT: u32 = 4;
/// Constitution gets this much as well, in hundredths of the style's XP.
pub const CONSTITUTION_XP_PERCENT: u32 = 133;
/// Unarmed swing speed, in beats.
pub const UNARMED_SPEED_BEATS: u8 = 4;
/// How far eating pushes back the next swing, in beats.
pub const EAT_DELAY_BEATS: u8 = 2;

/// Most health a creature of this Constitution level can have.
pub fn max_health(constitution: u8) -> u32 {
    u32::from(constitution) * HEALTH_PER_LEVEL
}

/// A character's levels in the order that matters to a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Levels {
    pub attack: u8,
    pub strength: u8,
    pub defence: u8,
    pub constitution: u8,
}

impl Levels {
    /// From XP by `Skill::index`.
    pub fn from_xp(xp: &[u32]) -> Levels {
        let level = |s: Skill| level_for_xp(xp.get(s.index()).copied().unwrap_or(0));
        Levels {
            attack: level(Skill::Attack),
            strength: level(Skill::Strength),
            defence: level(Skill::Defence),
            constitution: level(Skill::Constitution).max(1),
        }
    }
}

/// What gear adds to a fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bonuses {
    pub accuracy: u32,
    pub damage: u32,
    pub armour: u32,
}

/// The chance in thousandths that a swing lands, from the attacker's accuracy against the defender's armour.
pub fn hit_chance_permille(attack_level: u8, accuracy: u32, defence_level: u8, armour: u32) -> u32 {
    let roll = |level: u8, bonus: u32| (u64::from(level) + 8) * (u64::from(bonus) + 64);
    let (attack, defence) = (roll(attack_level, accuracy), roll(defence_level, armour));
    let chance = if attack > defence {
        1000 - 1000 * (defence + 2) / (2 * (attack + 1))
    } else {
        1000 * attack / (2 * (defence + 1))
    };
    chance as u32
}

/// The largest hit from this Strength level and weapon damage.
pub fn max_hit(strength_level: u8, weapon_damage: u32) -> u32 {
    ((u32::from(strength_level) + 8) * (weapon_damage + 64) / 64).max(1)
}

/// The skill hits train in each combat style, by the style's number: 0 (the default), 1, 2.
pub const STYLES: [Skill; 3] = [Skill::Attack, Skill::Strength, Skill::Defence];

/// The skill a style trains; a number that is no style trains the default.
pub fn style_skill(style: i32) -> Skill {
    usize::try_from(style)
        .ok()
        .and_then(|i| STYLES.get(i))
        .copied()
        .unwrap_or(STYLES[0])
}

/// XP for damage dealt, rounded to the nearest point: `(style, constitution)`.
pub fn xp_for_damage(damage: u32) -> (u32, u32) {
    let tenths = damage * COMBAT_XP_PER_HIT_POINT;
    let style = (tenths + HEALTH_PER_LEVEL / 2) / HEALTH_PER_LEVEL;
    let extra =
        (tenths * CONSTITUTION_XP_PERCENT + 50 * HEALTH_PER_LEVEL) / (100 * HEALTH_PER_LEVEL);
    (style, extra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_style_trains_its_own_skill() {
        assert_eq!(style_skill(0), Skill::Attack);
        assert_eq!(style_skill(1), Skill::Strength);
        assert_eq!(style_skill(2), Skill::Defence);
        assert_eq!(style_skill(-1), Skill::Attack);
        assert_eq!(style_skill(3), Skill::Attack);
    }

    #[test]
    fn health_is_ten_a_level() {
        assert_eq!(max_health(10), 100);
        assert_eq!(max_health(99), 990);
    }

    #[test]
    fn even_levels_and_gear_hit_a_little_under_half() {
        assert_eq!(hit_chance_permille(10, 0, 10, 0), 499);
    }

    #[test]
    fn a_stronger_attacker_hits_more_often() {
        let weak = hit_chance_permille(5, 0, 30, 20);
        let even = hit_chance_permille(30, 20, 30, 20);
        let strong = hit_chance_permille(60, 40, 30, 20);
        assert!(weak < even && even < strong, "{weak} {even} {strong}");
        assert!(strong < 1000);
    }

    #[test]
    fn armour_lowers_the_chance() {
        assert!(hit_chance_permille(20, 10, 20, 50) < hit_chance_permille(20, 10, 20, 0));
    }

    #[test]
    fn max_hit_at_known_levels() {
        assert_eq!(max_hit(1, 0), 9);
        assert_eq!(max_hit(10, 0), 18);
        assert_eq!(max_hit(10, 20), 23);
        assert_eq!(max_hit(99, 100), 274);
    }

    #[test]
    fn ten_damage_pays_four_xp_and_a_third_more_to_constitution() {
        assert_eq!(xp_for_damage(0), (0, 0));
        assert_eq!(xp_for_damage(10), (4, 5));
        assert_eq!(xp_for_damage(100), (40, 53));
    }

    #[test]
    fn a_new_character_has_level_10_constitution_and_level_1_elsewhere() {
        let xp: Vec<u32> = Skill::ALL.iter().map(|s| s.start_xp()).collect();
        let levels = Levels::from_xp(&xp);
        assert_eq!(
            levels,
            Levels {
                attack: 1,
                strength: 1,
                defence: 1,
                constitution: 10
            }
        );
    }
}
