//! The names a file may use. Each list grows with the first window that needs more.

use crate::containers::{BANK, EQUIPMENT, IMPLANTS, INVENTORY};
use crate::content::ContainerDef;
use crate::shop::SHOP_SLOTS;
use serde::Deserialize;
use std::collections::BTreeMap;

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
    Icon { Close = "close", Inventory = "inventory", Equipment = "equipment", Skills = "skills" }
);
name!(
    /// What a `picture` shows; each client has its own drawing.
    Picture { Health = "health", Total = "total" }
);
name!(
    /// Something the server sends that opens and closes a window.
    Event { Bank = "bank", Shop = "shop" }
);
name!(
    /// What the client does by itself. `Trade` buys or sells what is picked in a shop, `Back` leaves a
    /// skill's ladder.
    Action {
        Use = "use",
        Examine = "examine",
        Cancel = "cancel",
        Close = "close",
        Trade = "trade",
        Back = "back",
    }
);
name!(
    /// When a menu has an entry.
    Condition { Wearable = "wearable", Sellable = "sellable" }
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
name!(
    /// Where in the room it is given something stands.
    Align { Start = "start", Center = "center", End = "end" }
);
name!(Side { Top = "top", Bottom = "bottom", Left = "left", Right = "right" });
name!(
    /// What the player asks of the server. Its arguments come from where it is used.
    Intent {
        MoveItem = "move_item",
        BankMove = "bank_move",
        ItemAction = "item_action",
        Drop = "drop",
        Unequip = "unequip",
        Withdraw = "withdraw",
        BankEquip = "bank_equip",
        Deposit = "deposit",
        DepositWorn = "deposit_worn",
        DepositAll = "deposit_all",
        BankClose = "bank_close",
        Buy = "buy",
        Sell = "sell",
        ShopClose = "shop_close",
    }
);
name!(
    /// What the game keeps a window told of: items, words, an amount of Scrip or a list.
    Data {
        InventorySlots = "inventory.slots",
        EquipmentSlots = "equipment.slots",
        ImplantsSlots = "implants.slots",
        ImplantsLoad = "implants.load",
        ImplantsCharge = "implants.charge",
        SkillsHealth = "skills.health",
        SkillsTotal = "skills.total",
        SkillsTiles = "skills.tiles",
        SkillsLadder = "skills.ladder",
        BankSlots = "bank.slots",
        ShopSlots = "shop.slots",
        ShopName = "shop.name",
        ShopPicked = "shop.picked",
        ShopExamine = "shop.examine",
        ShopRefusal = "shop.refusal",
        ShopEach = "shop.each",
        ShopTotal = "shop.total",
        ShopMoney = "shop.money",
    }
);

/// What kind of thing a data name stands for, and so which widget can show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Items,
    Words,
    Price,
    /// Rows that the game makes.
    List,
}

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
            Intent::ItemAction | Intent::Drop | Intent::Deposit | Intent::Sell => {
                Role::Menu(Data::InventorySlots)
            }
            Intent::Withdraw | Intent::BankEquip => Role::Menu(Data::BankSlots),
            Intent::DepositWorn | Intent::Unequip => Role::Menu(Data::EquipmentSlots),
            Intent::DepositAll => Role::Button,
            Intent::Buy => Role::Menu(Data::ShopSlots),
            Intent::BankClose | Intent::ShopClose => Role::OnClose,
        }
    }

    pub fn takes_amount(self) -> bool {
        matches!(
            self,
            Intent::Withdraw | Intent::Deposit | Intent::Buy | Intent::Sell
        )
    }

    /// Whether its words may hold `{action}`, the item's own action.
    pub fn names_action(self) -> bool {
        matches!(self, Intent::ItemAction | Intent::BankEquip)
    }
}

impl Data {
    pub fn sort(self) -> Sort {
        match self {
            Data::InventorySlots
            | Data::EquipmentSlots
            | Data::ImplantsSlots
            | Data::BankSlots
            | Data::ShopSlots => Sort::Items,
            Data::ImplantsLoad
            | Data::ImplantsCharge
            | Data::SkillsHealth
            | Data::SkillsTotal
            | Data::ShopName
            | Data::ShopPicked
            | Data::ShopExamine
            | Data::ShopRefusal => Sort::Words,
            Data::SkillsTiles | Data::SkillsLadder => Sort::List,
            Data::ShopEach | Data::ShopTotal | Data::ShopMoney => Sort::Price,
        }
    }

    /// The character's container whose slots these are, if they are one's.
    pub fn container(self) -> Option<&'static str> {
        match self {
            Data::InventorySlots => Some(INVENTORY),
            Data::EquipmentSlots => Some(EQUIPMENT),
            Data::ImplantsSlots => Some(IMPLANTS),
            Data::BankSlots => Some(BANK),
            _ => None,
        }
    }

    /// How many slots each kind of items has.
    pub fn slot_counts(containers: &BTreeMap<String, ContainerDef>) -> BTreeMap<Data, usize> {
        let count = |data: Data| match data {
            Data::ShopSlots => Some(SHOP_SLOTS),
            data => Some(containers.get(data.container()?)?.slot_count()),
        };
        let all = Data::ALL.iter();
        all.filter_map(|data| Some((*data, count(*data)?)))
            .collect()
    }
}
