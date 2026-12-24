//! Checked numeric conversions for the Godot boundary (`Variant` integers are `i64`, render maths is `f32`).
//!
//! Nothing here wraps. Integers that do not fit are clamped (`shared::numeric` style); floats are rounded to the
//! nearest representable value, which for the ranges the game uses (tiles, ticks, byte counts) is exact.

pub use shared::numeric::sat_i64;

/// A tile coordinate as render-space `f32`. Exact for `|v| <= 2^24` (the world is a few thousand tiles wide);
/// beyond that it rounds to the nearest `f32`, which is as good as render maths can be.
#[expect(
    clippy::cast_precision_loss,
    reason = "tile coordinates are far below 2^24, where i32 -> f32 is exact; larger values round, never wrap"
)]
pub fn tile_f32(v: i32) -> f32 {
    v as f32
}

/// An angle in radians as 256ths of a turn.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a share of a turn is below 1, so this is below 256"
)]
pub fn turn_part(radians: f32) -> u8 {
    ((radians / std::f32::consts::TAU).rem_euclid(1.0) * 256.0) as u8
}

/// A small count (CPU cores) as `f32`; exact up to 2^24.
#[expect(
    clippy::cast_precision_loss,
    reason = "core counts are tiny; usize -> f32 is exact below 2^24 and merely rounds above"
)]
pub fn count_f32(n: usize) -> f32 {
    n as f32
}

/// A byte count as `f64`; exact up to 2^53 bytes (8 PiB).
#[expect(
    clippy::cast_precision_loss,
    reason = "byte counts below 2^53 are exact; larger ones round, which is fine for a MB readout"
)]
pub fn bytes_f64(n: u64) -> f64 {
    n as f64
}

/// A `usize` (slot index, step count, length) as a Godot `Variant` integer, clamped to `i64::MAX`.
pub fn usize_i64(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// An entity id for a `PackedInt32Array`; ids above `i32::MAX` clamp instead of going negative.
pub fn id_i32(id: u32) -> i32 {
    i32::try_from(id).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_convert_exactly_in_range() {
        assert!(tile_f32(0).abs() < f32::EPSILON);
        assert!((tile_f32(-3000) + 3000.0).abs() < f32::EPSILON);
        assert!((tile_f32(1 << 24) - 16_777_216.0).abs() < f32::EPSILON);
        assert!(tile_f32(i32::MAX).is_finite());
    }

    #[test]
    fn counts_and_bytes() {
        assert!((count_f32(4) - 4.0).abs() < f32::EPSILON);
        assert!((bytes_f64(1_048_576) - 1_048_576.0).abs() < f64::EPSILON);
        assert!(bytes_f64(u64::MAX).is_finite());
    }

    #[test]
    fn integers_clamp_instead_of_wrapping() {
        assert_eq!(usize_i64(7), 7);
        assert_eq!(usize_i64(usize::MAX), i64::MAX);
        assert_eq!(id_i32(5), 5);
        assert_eq!(id_i32(u32::MAX), i32::MAX);
        assert_eq!(sat_i64(u64::MAX), i64::MAX);
    }
}
