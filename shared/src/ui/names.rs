//! The names a file may use. Each list grows with the first window that needs more.

use crate::containers::{BANK, EQUIPMENT, INVENTORY};
use serde::Deserialize;

macro_rules! name {
    ($(#[$about:meta])* $name:ident { $($(#[$each:meta])* $item:ident),+ $(,)? }) => {
        $(#[$about])*
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$each])* $item),+ }
    };
}

name!(Placement { Dock, Center });
name!(
    /// A small drawing; each client has its own.
    Icon { Close, Inventory }
);
name!(
    /// Something the server sends that opens and closes a window.
    Event { Bank }
);
name!(
    /// What the client does by itself.
    Action {
        Use,
        Examine,
        Cancel,
        Close
    }
);
name!(
    /// When a menu has an entry.
    Condition { Wearable }
);
name!(
    /// What a tooltip adds under the item's name.
    Extra {
        Restores,
        GearCompare
    }
);
name!(
    /// A typeface; each client has its own file.
    Face {
        Inter,
        BarlowCondensedSemibold,
        PlexMono
    }
);
name!(Side {
    Top,
    Bottom,
    Left,
    Right
});
name!(
    /// What the player asks of the server. Its arguments come from where it is used.
    Intent {
        MoveItem,
        BankMove,
        ItemAction,
        Drop,
        Withdraw,
        BankEquip,
        Deposit,
        DepositWorn,
        DepositAll,
        BankClose,
    }
);
name!(
    /// Items the server keeps the client told of.
    Data {
        #[serde(rename = "inventory.slots")]
        InventorySlots,
        #[serde(rename = "equipment.slots")]
        EquipmentSlots,
        #[serde(rename = "bank.slots")]
        BankSlots,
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

    pub fn name(self) -> &'static str {
        match self {
            Data::InventorySlots => "inventory.slots",
            Data::EquipmentSlots => "equipment.slots",
            Data::BankSlots => "bank.slots",
        }
    }
}
