//! The gear slots. Worn items live in a [`crate::inventory::Container`] with one slot per variant, in this order.

use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GearSlot {
    Head,
    Body,
    Legs,
    Hands,
    Feet,
    MainHand,
    OffHand,
    Back,
    Neck,
    Ring,
    Ammo,
    Pocket,
}

impl GearSlot {
    pub const ALL: [GearSlot; 12] = [
        GearSlot::Head,
        GearSlot::Body,
        GearSlot::Legs,
        GearSlot::Hands,
        GearSlot::Feet,
        GearSlot::MainHand,
        GearSlot::OffHand,
        GearSlot::Back,
        GearSlot::Neck,
        GearSlot::Ring,
        GearSlot::Ammo,
        GearSlot::Pocket,
    ];

    /// Its place in the worn container.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            GearSlot::Head => "Head",
            GearSlot::Body => "Body",
            GearSlot::Legs => "Legs",
            GearSlot::Hands => "Hands",
            GearSlot::Feet => "Feet",
            GearSlot::MainHand => "Main hand",
            GearSlot::OffHand => "Off hand",
            GearSlot::Back => "Back",
            GearSlot::Neck => "Neck",
            GearSlot::Ring => "Ring",
            GearSlot::Ammo => "Ammo",
            GearSlot::Pocket => "Pocket",
        }
    }

    /// Whether what is worn here is drawn on the character, so others are told of it.
    pub fn shows(self) -> bool {
        matches!(
            self,
            GearSlot::Head | GearSlot::MainHand | GearSlot::OffHand | GearSlot::Back
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_slots_in_container_order() {
        for (i, slot) in GearSlot::ALL.into_iter().enumerate() {
            assert_eq!(slot.index(), i);
        }
    }
}
