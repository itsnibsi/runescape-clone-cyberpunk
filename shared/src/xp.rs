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
            // `level` is at most 99, so this is exact in an `f64`.
            let x = f64::from(u32::try_from(level - 1).unwrap_or(0));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the term is positive and below 10^4, so the floor fits a u64 exactly"
            )]
            let term = (x + 300.0 * (x / 7.0).exp2()).floor() as u64;
            points += term;
            // At most 13_034_431 * 4 / 4 at level 99, far below u32::MAX.
            out[level - 1] = u32::try_from(points / 4).unwrap_or(u32::MAX);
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
    // At most `MAX_LEVEL` (99) thresholds can be <= xp.
    u8::try_from(table().partition_point(|&threshold| threshold <= xp)).unwrap_or(MAX_LEVEL)
}

/// Clamp an XP total to [`MAX_XP`].
pub fn clamp_xp(xp: u64) -> u32 {
    u32::try_from(xp.min(u64::from(MAX_XP))).unwrap_or(MAX_XP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn level_is_in_range_and_monotone(a in any::<u32>(), b in any::<u32>()) {
            let (lo, hi) = (a.min(b), a.max(b));
            prop_assert!((1..=MAX_LEVEL).contains(&level_for_xp(lo)));
            prop_assert!(level_for_xp(lo) <= level_for_xp(hi));
        }

        #[test]
        fn clamp_never_exceeds_the_cap_or_changes_small_values(xp in any::<u64>()) {
            prop_assert!(clamp_xp(xp) <= MAX_XP);
            if xp <= u64::from(MAX_XP) {
                prop_assert_eq!(u64::from(clamp_xp(xp)), xp);
            } else {
                prop_assert_eq!(clamp_xp(xp), MAX_XP);
            }
        }
    }

    #[test]
    fn extreme_xp_is_level_99() {
        assert_eq!(level_for_xp(u32::MAX), MAX_LEVEL);
        assert_eq!(clamp_xp(u64::MAX), MAX_XP);
    }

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
        assert_eq!(clamp_xp(u64::from(MAX_XP)), MAX_XP);
        assert_eq!(clamp_xp(u64::from(MAX_XP) + 1), MAX_XP);
        assert_eq!(clamp_xp(u64::MAX), MAX_XP);
    }
}
