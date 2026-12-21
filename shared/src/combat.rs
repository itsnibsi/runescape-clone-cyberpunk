//! The maths of a fight, pure so it can be tested to the number. The world supplies the dice.

use crate::stats::StatId;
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

/// After any swing or ability, how long before the next ability, in beats.
pub const GLOBAL_COOLDOWN_BEATS: u8 = 3;
/// Adrenaline is a percentage.
pub const ADRENALINE_MAX: u8 = 100;
/// What an ordinary swing builds.
pub const ADRENALINE_AUTO: u8 = 2;
/// What a basic ability builds, and what the other kinds need and spend.
pub const ADRENALINE_BASIC: u8 = 10;
pub const ADRENALINE_THRESHOLD: u8 = 50;
pub const ADRENALINE_ULTIMATE: u8 = 100;
/// Adrenaline lost each beat once a fight has gone quiet.
pub const ADRENALINE_DRAIN: u8 = 5;
/// A bleed does its damage in parts this many beats apart.
pub const BLEED_EVERY_BEATS: u8 = 2;

/// How an ability stands to adrenaline.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AbilityKind {
    Basic,
    Threshold,
    Ultimate,
    /// From a fitted implant: it spends charge, and neither needs nor builds adrenaline.
    Implant,
}

impl AbilityKind {
    /// Adrenaline that has to be held to use it.
    pub fn cost(self) -> u8 {
        match self {
            AbilityKind::Basic | AbilityKind::Implant => 0,
            AbilityKind::Threshold => ADRENALINE_THRESHOLD,
            AbilityKind::Ultimate => ADRENALINE_ULTIMATE,
        }
    }

    /// Adrenaline after using it, from `held`, which is at least its cost.
    pub fn after(self, held: u8) -> u8 {
        match self {
            AbilityKind::Basic => held.saturating_add(ADRENALINE_BASIC).min(ADRENALINE_MAX),
            _ => held.saturating_sub(self.cost()),
        }
    }
}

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
    pub ranged: u8,
}

impl Levels {
    /// From XP by stat number.
    pub fn from_xp(xp: &[u32]) -> Levels {
        let level = |s: StatId| level_for_xp(xp.get(s.index()).copied().unwrap_or(0));
        Levels {
            attack: level(StatId::ATTACK),
            strength: level(StatId::STRENGTH),
            defence: level(StatId::DEFENCE),
            constitution: level(StatId::CONSTITUTION).max(1),
            ranged: level(StatId::RANGED),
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
    // Both branches stay within 0..=1000.
    u32::try_from(chance).map_or(1000, |c| c.min(1000))
}

/// The largest hit from this Strength level and weapon damage.
pub fn max_hit(strength_level: u8, weapon_damage: u32) -> u32 {
    ((u32::from(strength_level) + 8) * (weapon_damage + 64) / 64).max(1)
}

/// The skills hits train in each combat style, by the style's number: 0 (the default) Attack, 1 Strength, 2 Defence,
/// 3 Controlled, which shares the XP between all three.
pub const STYLES: [&[StatId]; 4] = [
    &[StatId::ATTACK],
    &[StatId::STRENGTH],
    &[StatId::DEFENCE],
    &[StatId::ATTACK, StatId::STRENGTH, StatId::DEFENCE],
];

/// What a style trains; a number that is no style trains the default.
pub fn style_skills(style: i32) -> &'static [StatId] {
    usize::try_from(style)
        .ok()
        .and_then(|i| STYLES.get(i))
        .copied()
        .unwrap_or(STYLES[0])
}

/// `total` cut into `parts` shares that differ by one at most; the odd points start at share `first`.
pub fn share(total: u32, parts: u32, first: u32, index: u32) -> u32 {
    total / parts + u32::from((index + parts - first % parts) % parts < total % parts)
}

/// One number for how dangerous a fighter is.
pub fn combat_level(levels: Levels) -> u32 {
    let guard = u32::from(levels.defence) + u32::from(levels.constitution);
    // Whichever way they fight best.
    let melee = u32::from(levels.attack) + u32::from(levels.strength);
    let blows = melee.max(2 * u32::from(levels.ranged));
    (guard * 250 + blows * 325) / 1000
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
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn hit_chance_is_a_permille(a in any::<u8>(), acc in any::<u32>(), d in any::<u8>(), arm in any::<u32>()) {
            prop_assert!(hit_chance_permille(a, acc, d, arm) <= 1000);
        }
    }

    #[test]
    fn each_style_trains_its_own_skill() {
        assert_eq!(style_skills(0), [StatId::ATTACK]);
        assert_eq!(style_skills(1), [StatId::STRENGTH]);
        assert_eq!(style_skills(2), [StatId::DEFENCE]);
        assert_eq!(style_skills(3).len(), 3);
        assert_eq!(style_skills(-1), [StatId::ATTACK]);
        assert_eq!(style_skills(4), [StatId::ATTACK]);
    }

    #[test]
    fn shares_add_up_and_the_odd_points_move_round() {
        for first in 0..3 {
            let shares: Vec<u32> = (0..3).map(|i| share(4, 3, first, i)).collect();
            assert_eq!(shares.iter().sum::<u32>(), 4, "{shares:?}");
            assert_eq!(shares[first as usize], 2, "{shares:?}");
        }
    }

    #[test]
    fn combat_level_at_known_levels() {
        let levels = |attack, strength, defence, constitution| Levels {
            attack,
            strength,
            defence,
            constitution,
            ranged: 1,
        };
        assert_eq!(combat_level(levels(1, 1, 1, 10)), 3);
        assert_eq!(combat_level(levels(99, 99, 99, 99)), 113);
        let marksman = Levels {
            ranged: 99,
            ..levels(1, 1, 99, 99)
        };
        assert_eq!(combat_level(marksman), 113);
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
        // Level 1 everywhere and level 10 Constitution, as `content/data/core/stats.toml` declares.
        let mut xp = vec![0; 9];
        xp[StatId::CONSTITUTION.index()] = crate::xp::xp_for_level(START_CONSTITUTION);
        let levels = Levels::from_xp(&xp);
        assert_eq!(
            levels,
            Levels {
                attack: 1,
                strength: 1,
                defence: 1,
                constitution: 10,
                ranged: 1
            }
        );
    }
}
