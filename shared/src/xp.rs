//! Classic XP curve: level <-> XP math.

/// Highest level.
pub const MAX_LEVEL: u8 = 99;
/// Hard XP cap per skill.
pub const MAX_XP: u32 = 200_000_000;

use std::sync::OnceLock;

/// `TABLE[l - 1]` = total XP for level `l`.
///
/// Built from `floor(sum_{x=1}^{l-1} floor(x + 300 * 2^(x/7)) / 4)`. The per-term `floor` is applied before
/// summing, so a last-ulp libm difference between platforms could only matter at an exact integer boundary; the
/// known-value tests run on all three CI platforms to catch that.
fn table() -> &'static [u32; MAX_LEVEL as usize] {
    static TABLE: OnceLock<[u32; MAX_LEVEL as usize]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut out = [0u32; MAX_LEVEL as usize];
        let mut points: u64 = 0;
        for level in 2..=MAX_LEVEL as usize {
            let x = (level - 1) as f64;
            points += (x + 300.0 * (x / 7.0).exp2()).floor() as u64;
            out[level - 1] = (points / 4) as u32;
        }
        out
    })
}

/// Total XP needed to reach `level`. Levels are clamped to 1..=99.
pub fn xp_for_level(level: u8) -> u32 {
    table()[level.clamp(1, MAX_LEVEL) as usize - 1]
}

/// Level for a given XP total (1..=99).
pub fn level_for_xp(xp: u32) -> u8 {
    table().partition_point(|&threshold| threshold <= xp) as u8
}

/// Clamp an XP total to [`MAX_XP`].
pub fn clamp_xp(xp: u64) -> u32 {
    xp.min(MAX_XP as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_xp_values() {
        assert_eq!(xp_for_level(1), 0);
        assert_eq!(xp_for_level(2), 83);
        assert_eq!(xp_for_level(10), 1_154);
        assert_eq!(xp_for_level(50), 101_333);
        assert_eq!(xp_for_level(92), 6_517_253);
        assert_eq!(xp_for_level(99), 13_034_431);
    }

    #[test]
    fn level_for_xp_inverts_at_every_boundary() {
        for l in 1..=MAX_LEVEL {
            assert_eq!(level_for_xp(xp_for_level(l)), l);
            if l > 1 {
                assert_eq!(level_for_xp(xp_for_level(l) - 1), l - 1);
            }
        }
    }

    #[test]
    fn xp_above_99_stays_99() {
        assert_eq!(level_for_xp(13_034_431), 99);
        assert_eq!(level_for_xp(MAX_XP), 99);
    }

    #[test]
    fn table_is_strictly_increasing() {
        for l in 1..MAX_LEVEL {
            assert!(xp_for_level(l) < xp_for_level(l + 1));
        }
    }

    #[test]
    fn clamp_caps_at_max() {
        assert_eq!(clamp_xp(5), 5);
        assert_eq!(clamp_xp(MAX_XP as u64), MAX_XP);
        assert_eq!(clamp_xp(MAX_XP as u64 + 1), MAX_XP);
        assert_eq!(clamp_xp(u64::MAX), MAX_XP);
    }
}
