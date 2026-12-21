//! The arithmetic of gathering and cooking (moves to scripts in cut 5 of the rework).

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
}
