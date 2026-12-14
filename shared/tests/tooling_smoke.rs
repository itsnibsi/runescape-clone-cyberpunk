//! Smoke tests proving `proptest` and `insta` work in the workspace.

use proptest::prelude::*;
use shared::commands::PLACES;
use shared::content::VarbitDef;
use shared::inventory::{Container, INVENTORY_SLOTS};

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
        let mut bag = Container::new(INVENTORY_SLOTS);
        prop_assert!(!bag.add(item, 0, true));
        let ok = bag.add(item, count, false);
        prop_assert_eq!(ok, count as usize <= INVENTORY_SLOTS);
    }
}

#[test]
fn places_table_snapshot() {
    let summary: Vec<String> = PLACES
        .iter()
        .map(|(name, x, y, level)| format!("{name}: {x},{y},{level}"))
        .collect();
    insta::assert_snapshot!(summary.join("\n"), @r"
    junction: 32,32,0
    hill: 28,73,0
    pit: 6,36,0
    salvage: 20,17,0
    canal: 40,13,0
    dog: 56,53,0
    cokeworks: 280,45,0
    highway: 345,30,0
    acres: 473,22,0
    railyard: 207,52,-1
    arena: 32,544,0
    ");
}
