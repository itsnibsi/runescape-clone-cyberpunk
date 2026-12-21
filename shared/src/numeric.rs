//! Checked and saturating conversions for numbers that matter (counts, slots, XP, coordinates, ticks).
//!
//! `as` silently wraps or truncates. These helpers never do: a value that does not fit is clamped to the
//! target's range, which is the safe direction for every caller (a slot index that does not fit is out of range
//! anyway; a duration that long is "forever"). Where a clamp would hide a bug, use `try_from` and handle the error.

/// `usize` to `u8`, clamped to `u8::MAX`.
pub fn sat_u8(n: usize) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

/// `usize` to `u32`, clamped to `u32::MAX`.
pub fn sat_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `u64` to `u32`, clamped to `u32::MAX`.
pub fn sat_u32_from_u64(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `u128` to `u64`, clamped to `u64::MAX`.
pub fn sat_u64(n: u128) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// `usize` to `i32`, clamped to `i32::MAX`.
pub fn sat_i32(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// `u64` to `i64`, clamped to `i64::MAX`.
pub fn sat_i64(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn clamps_at_the_edges() {
        assert_eq!(sat_u8(255), 255);
        assert_eq!(sat_u8(256), 255);
        assert_eq!(sat_u32_from_u64(u64::from(u32::MAX) + 1), u32::MAX);
        assert_eq!(sat_u64(u128::MAX), u64::MAX);
        assert_eq!(sat_i64(u64::MAX), i64::MAX);
        assert_eq!(sat_i32(usize::MAX), i32::MAX);
        assert_eq!(sat_u32(7), 7);
    }

    proptest! {
        #[test]
        fn never_wraps(n in any::<u64>()) {
            prop_assert!(i128::from(sat_i64(n)) <= i128::from(n));
            prop_assert!(u64::from(sat_u32_from_u64(n)) <= n);
            prop_assert_eq!(u32::try_from(n).is_ok(), u64::from(sat_u32_from_u64(n)) == n);
        }
    }
}
