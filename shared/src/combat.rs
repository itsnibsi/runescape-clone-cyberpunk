//! What combat leaves in Rust. The rules of a fight (hit chance, damage, XP for it, styles) are scripts
//! (`content/scripts/server/shared/combat.luau`); what stays here is the constants the engine and the client share,
//! hit points per level, and **display copies** of `max_hit` and `combat_level` that the client's examine and compare
//! panels use because it runs no scripts. A server test keeps the copies equal to the scripts' answers.

use crate::stats::StatId;
use crate::xp::level_for_xp;

/// Constitution level of a new character.
pub const START_CONSTITUTION: u8 = 10;
/// Health per Constitution level.
pub const HEALTH_PER_LEVEL: u32 = 10;
/// Unarmed swing speed, in beats.
pub const UNARMED_SPEED_BEATS: u8 = 4;
/// How far eating pushes back the next swing, in beats.
pub const EAT_DELAY_BEATS: u8 = 3;

/// After any swing or ability, how long before the next ability, in beats.
pub const GLOBAL_COOLDOWN_BEATS: u8 = 2;
/// Adrenaline is a percentage.
pub const ADRENALINE_MAX: u8 = 100;
/// What an ordinary swing builds.
pub const ADRENALINE_AUTO: u8 = 2;
/// What a basic ability builds, and what the other kinds need and spend.
pub const ADRENALINE_BASIC: u8 = 10;
/// What a basic ability builds when it was not pressed but used by itself.
pub const ADRENALINE_BASIC_AUTO: u8 = 5;
/// What a good answer to a blow being wound up gives.
pub const ADRENALINE_ANSWER: u8 = 15;
pub const ADRENALINE_THRESHOLD: u8 = 50;
pub const ADRENALINE_ULTIMATE: u8 = 100;
/// Adrenaline lost each beat once a fight has gone quiet.
pub const ADRENALINE_DRAIN: u8 = 5;
/// How many ticks a parry turns blows for, counted from the one that hears it, and how long before the next.
pub const PARRY_TICKS: u64 = 5;
pub const PARRY_WAIT_TICKS: u64 = 30;
/// A dodge this many ticks or fewer before the blow lands is a late one.
pub const LATE_DODGE_TICKS: u64 = 8;
/// How long a creature reels, open to blows, after a good answer.
pub const OPEN_BEATS: u32 = 4;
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

/// The largest hit from this Strength level and weapon damage.
pub fn max_hit(strength_level: u8, weapon_damage: u32) -> u32 {
    ((u32::from(strength_level) + 8) * (weapon_damage + 64) / 64).max(1)
}

/// Levels the chosen style adds to what `max_hit` takes: Strength for Aggressive and Controlled, or with a gun Ranged for
/// Accurate.
pub fn style_strength(style: u8, gun: bool) -> u8 {
    match (gun, style) {
        (true, 0) | (false, 1) => 3,
        (false, 3) => 1,
        // A number that is no style of a gun's is its first.
        (true, 3..) => 3,
        _ => 0,
    }
}

/// One number for how dangerous a fighter is.
pub fn combat_level(levels: Levels) -> u32 {
    let guard = u32::from(levels.defence) + u32::from(levels.constitution);
    // Whichever way they fight best.
    let melee = u32::from(levels.attack) + u32::from(levels.strength);
    let blows = melee.max(2 * u32::from(levels.ranged));
    (guard * 250 + blows * 325) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn max_hit_at_known_levels() {
        assert_eq!(max_hit(1, 0), 9);
        assert_eq!(max_hit(10, 0), 18);
        assert_eq!(max_hit(10, 20), 23);
        assert_eq!(max_hit(99, 100), 274);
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
