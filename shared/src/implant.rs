//! Implants: a second layer worn with gear. Fitted ones live in a [`crate::inventory::Container`], one slot per name in
//! `container.implants` (`crate::containers::Layout`).

/// The most load that can be fitted at a Constitution level.
pub fn capacity(constitution: u8) -> u32 {
    5 + u32::from(constitution) / 3
}
