//! The names a file may use. Each list grows with the first window that needs more.

use crate::containers::{BANK, EQUIPMENT, INVENTORY};
use serde::Deserialize;

macro_rules! name {
    ($(#[$about:meta])* $name:ident { $($item:ident = $written:literal),+ $(,)? }) => {
        $(#[$about])*
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
        pub enum $name { $(#[serde(rename = $written)] $item),+ }

        impl $name {
            /// As it is written in a file.
            pub fn name(self) -> &'static str {
                match self { $($name::$item => $written),+ }
            }

            pub const ALL: &[$name] = &[$($name::$item),+];

            /// The one written so.
            pub fn named(name: &str) -> Option<$name> {
                match name { $($written => Some($name::$item),)+ _ => None }
            }
        }
    };
}

name!(Placement { Dock = "dock", Center = "center" });
name!(
    /// A small drawing; each client has its own.
    Icon { Close = "close", Inventory = "inventory" }
);
name!(
    /// Something the server sends that opens and closes a window.
    Event { Bank = "bank" }
);
name!(
    /// What the client does by itself.
    Action { Use = "use", Examine = "examine", Cancel = "cancel", Close = "close" }
);
name!(
    /// When a menu has an entry.
    Condition { Wearable = "wearable" }
);
name!(
    /// What a tooltip adds under the item's name.
    Extra { Restores = "restores", GearCompare = "gear_compare" }
);
name!(
    /// A typeface; each client has its own file.
    Face {
        Inter = "inter",
        BarlowCondensedSemibold = "barlow_condensed_semibold",
        PlexMono = "plex_mono",
    }
);
name!(Side { Top = "top", Bottom = "bottom", Left = "left", Right = "right" });
name!(
    /// What the player asks of the server. Its arguments come from where it is used.
    Intent {
        MoveItem = "move_item",
        BankMove = "bank_move",
        ItemAction = "item_action",
        Drop = "drop",
        Withdraw = "withdraw",
        BankEquip = "bank_equip",
        Deposit = "deposit",
        DepositWorn = "deposit_worn",
        DepositAll = "deposit_all",
        BankClose = "bank_close",
    }
);
name!(
    /// Items the server keeps the client told of.
    Data {
        InventorySlots = "inventory.slots",
        EquipmentSlots = "equipment.slots",
        BankSlots = "bank.slots",
    }
);

/// Where an intent may stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Drag(Data),
    Menu(Data),
    Button,
    OnClose,
}

impl Intent {
    pub fn role(self) -> Role {
        match self {
            Intent::MoveItem => Role::Drag(Data::InventorySlots),
            Intent::BankMove => Role::Drag(Data::BankSlots),
            Intent::ItemAction | Intent::Drop | Intent::Deposit => Role::Menu(Data::InventorySlots),
            Intent::Withdraw | Intent::BankEquip => Role::Menu(Data::BankSlots),
            Intent::DepositWorn => Role::Menu(Data::EquipmentSlots),
            Intent::DepositAll => Role::Button,
            Intent::BankClose => Role::OnClose,
        }
    }

    pub fn takes_amount(self) -> bool {
        matches!(self, Intent::Withdraw | Intent::Deposit)
    }

    /// Whether its words may hold `{action}`, the item's own action.
    pub fn names_action(self) -> bool {
        matches!(self, Intent::ItemAction | Intent::BankEquip)
    }
}

impl Data {
    /// The container whose slots these are.
    pub fn container(self) -> &'static str {
        match self {
            Data::InventorySlots => INVENTORY,
            Data::EquipmentSlots => EQUIPMENT,
            Data::BankSlots => BANK,
        }
    }
}
