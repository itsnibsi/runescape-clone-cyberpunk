//! The skills that exist. Saves and the protocol refer to a skill by its index, so this list is append-only.

use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Skill {
    Salvaging,
    Fabrication,
    Fishing,
    Cooking,
    Attack,
    Strength,
    Defence,
    Constitution,
    Ranged,
}

impl Skill {
    pub const ALL: [Skill; 9] = [
        Skill::Salvaging,
        Skill::Fabrication,
        Skill::Fishing,
        Skill::Cooking,
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Constitution,
        Skill::Ranged,
    ];

    /// The XP a new character has: level 1 everywhere but Constitution, which starts at 10.
    pub fn start_xp(self) -> u32 {
        match self {
            Skill::Constitution => crate::xp::xp_for_level(crate::combat::START_CONSTITUTION),
            _ => 0,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// As the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            Skill::Salvaging => "Salvaging",
            Skill::Fabrication => "Fabrication",
            Skill::Fishing => "Fishing",
            Skill::Cooking => "Cooking",
            Skill::Attack => "Attack",
            Skill::Strength => "Strength",
            Skill::Defence => "Defence",
            Skill::Constitution => "Constitution",
            Skill::Ranged => "Ranged",
        }
    }

    /// From the lowercase name content and commands use.
    pub fn from_name(name: &str) -> Option<Skill> {
        let mut skills = Skill::ALL.into_iter();
        skills.find(|s| s.name().to_lowercase() == name)
    }

    /// The option on a station that makes things with this skill, for those that make.
    pub fn make_option(self) -> Option<&'static str> {
        match self {
            Skill::Fabrication => Some("Fabricate"),
            Skill::Cooking => Some("Cook"),
            _ => None,
        }
    }

    /// The option that gathers with this skill, for those that gather.
    pub fn gather_option(self) -> Option<&'static str> {
        match self {
            Skill::Salvaging => Some("Salvage"),
            Skill::Fishing => Some("Fish"),
            _ => None,
        }
    }

    /// Beats one turn of this skill's work takes (a swing, a cast, one thing made); 0 for skills that don't work
    /// in turns. The server waits this long and the Simulation Lab divides by it.
    pub fn turn_beats(self) -> u64 {
        match self {
            Skill::Salvaging | Skill::Fishing | Skill::Fabrication => 4,
            Skill::Cooking => 3,
            _ => 0,
        }
    }
}

/// Levels above the requirement at which a gather's chance stops improving.
pub const CHANCE_SPAN: u32 = 20;

/// Percent chance a gathering turn brings something: `chance[0]` at the level it needs, rising evenly to `chance[1]`
/// `CHANCE_SPAN` levels above it.
pub fn gather_chance(chance: [u8; 2], level: u8, needed: u8) -> u32 {
    let above = u32::from(level.saturating_sub(needed)).min(CHANCE_SPAN);
    let [low, high] = chance.map(u32::from);
    low + high.saturating_sub(low) * above / CHANCE_SPAN
}

/// Percent chance a turn at a fire burns what it makes: `chance` at the recipe's level, falling evenly to nothing at
/// `stops`.
pub fn burn_chance(chance: u8, stops: u8, level: u8, needed: u8) -> u32 {
    let span = u32::from(stops.saturating_sub(needed)).max(1);
    let short = u32::from(stops.saturating_sub(level)).min(span);
    u32::from(chance) * short / span
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gather_improves_evenly_then_stops() {
        assert_eq!(gather_chance([20, 60], 5, 5), 20);
        assert_eq!(gather_chance([20, 60], 15, 5), 40);
        assert_eq!(gather_chance([20, 60], 25, 5), 60);
        assert_eq!(gather_chance([20, 60], 90, 5), 60);
        assert_eq!(gather_chance([20, 60], 1, 5), 20);
    }

    #[test]
    fn a_burn_falls_to_nothing_at_its_stop() {
        assert_eq!(burn_chance(40, 11, 1, 1), 40);
        assert_eq!(burn_chance(40, 11, 6, 1), 20);
        assert_eq!(burn_chance(40, 11, 11, 1), 0);
        assert_eq!(burn_chance(40, 11, 60, 1), 0);
        assert_eq!(burn_chance(40, 1, 1, 1), 0);
    }

    #[test]
    fn turns_take_their_beats() {
        let beats: Vec<(&str, u64)> = Skill::ALL
            .iter()
            .map(|s| (s.name(), s.turn_beats()))
            .collect();
        for (name, expected) in [
            ("Salvaging", 4),
            ("Fabrication", 4),
            ("Fishing", 4),
            ("Cooking", 3),
            ("Attack", 0),
        ] {
            assert!(
                beats.contains(&(name, expected)),
                "{name} should take {expected} beats"
            );
        }
    }

    #[test]
    fn skills_keep_their_numbers() {
        let names: Vec<&str> = Skill::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(
            names,
            [
                "Salvaging",
                "Fabrication",
                "Fishing",
                "Cooking",
                "Attack",
                "Strength",
                "Defence",
                "Constitution",
                "Ranged"
            ]
        );
        for (i, skill) in Skill::ALL.into_iter().enumerate() {
            assert_eq!(skill.index(), i);
        }
    }

    #[test]
    fn a_skill_is_found_by_its_lowercase_name() {
        assert_eq!(Skill::from_name("fishing"), Some(Skill::Fishing));
        assert_eq!(Skill::from_name("Fishing"), None);
        assert_eq!(Skill::from_name("sailing"), None);
    }
}
