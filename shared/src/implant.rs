//! Implants: a second layer worn with gear. Fitted ones live in a [`crate::inventory::Container`] with one slot per
//! variant, in this order.

use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImplantSlot {
    Neural,
    Ocular,
    Skeletal,
    Arms,
    Legs,
    Circulatory,
    Dermal,
    OsCore,
}

impl ImplantSlot {
    pub const ALL: [ImplantSlot; 8] = [
        ImplantSlot::Neural,
        ImplantSlot::Ocular,
        ImplantSlot::Skeletal,
        ImplantSlot::Arms,
        ImplantSlot::Legs,
        ImplantSlot::Circulatory,
        ImplantSlot::Dermal,
        ImplantSlot::OsCore,
    ];

    /// Its place in the implant container.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            ImplantSlot::Neural => "Neural",
            ImplantSlot::Ocular => "Ocular",
            ImplantSlot::Skeletal => "Skeletal",
            ImplantSlot::Arms => "Arms",
            ImplantSlot::Legs => "Legs",
            ImplantSlot::Circulatory => "Circulatory",
            ImplantSlot::Dermal => "Dermal",
            ImplantSlot::OsCore => "OS core",
        }
    }
}

/// Charge is a percentage; a new character starts full.
pub const CHARGE_MAX: u8 = 100;

/// The most load that can be fitted at a Constitution level.
pub fn capacity(constitution: u8) -> u32 {
    5 + u32::from(constitution) / 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_slots_in_container_order() {
        for (i, slot) in ImplantSlot::ALL.into_iter().enumerate() {
            assert_eq!(slot.index(), i);
        }
    }
}
