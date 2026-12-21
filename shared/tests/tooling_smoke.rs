//! Smoke tests proving `proptest` and `insta` work in the workspace.

use proptest::prelude::*;
use shared::containers::Layout;
use shared::content::VarbitDef;
use shared::inventory::Container;

proptest! {
    #[test]
    fn varbit_round_trip_preserves_other_bits(
        base in any::<i32>(),
        lsb in 0u8..32,
        width in 1u8..=32,
        raw_value in any::<u32>(),
    ) {
        let msb = lsb.saturating_add(width - 1).min(31);
        let span = u32::from(msb - lsb) + 1;
        let mask = if span == 32 { u32::MAX } else { (1u32 << span) - 1 };
        let value = raw_value & mask;
        let def = VarbitDef {
            var: "var.test".into(),
            lsb,
            msb,
        };
        let updated = def.write(base, value).expect("masked value fits");
        prop_assert_eq!(def.read(updated), value);
        let untouched_mask = !(mask.checked_shl(u32::from(lsb)).unwrap_or(0));
        prop_assert_eq!(updated.cast_unsigned() & untouched_mask, base.cast_unsigned() & untouched_mask);
    }

    #[test]
    fn container_rejects_zero_and_respects_slot_capacity(
        item in 1u32..100,
        count in 1u32..50,
    ) {
        let mut bag = Container::new(Layout::shipped().inventory);
        prop_assert!(!bag.add(item, 0, true));
        let ok = bag.add(item, count, false);
        prop_assert_eq!(ok, count as usize <= Layout::shipped().inventory);
    }
}
