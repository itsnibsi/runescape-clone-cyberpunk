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
    Icon { Close = "close", Inventory = "inventory", Equipment = "equipment", Skills = "skills", Character = "character", Journal = "journal", Combat = "combat", Abilities = "abilities", Messages = "messages" }
);
name!(
    /// What a `picture` shows; each client has its own drawing.
    Picture { Health = "health", Total = "total" }
);
name!(
    /// Something the server sends that opens and closes a window.
    Event { Bank = "bank", Shop = "shop", Trade = "trade", Exchange = "exchange" }
);
name!(
    /// What the client does by itself. `Trade` buys or sells what is picked in a shop or makes an Exchange offer, `Back` leaves a
    /// skill's ladder, `Send` says what is typed, `Accept` accepts a trade with another player.
    Action {
        Use = "use",
        Examine = "examine",
        Cancel = "cancel",
        Close = "close",
        Trade = "trade",
        Back = "back",
        Send = "send",
        Accept = "accept",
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
        TradeOffer = "trade_offer",
        TradeWithdraw = "trade_withdraw",
        TradeDecline = "trade_decline",
        ExchangeClose = "exchange_close",
    }
);
name!(
    /// What the game keeps a window told of: items, words, an amount of Scrip, a list or a choice.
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
        CharacterLevel = "character.level",
        CharacterHealth = "character.health",
        CharacterMaxHit = "character.max_hit",
        CharacterAccuracy = "character.accuracy",
        CharacterArmour = "character.armour",
        CharacterPlaytime = "character.playtime",
        CharacterGathered = "character.gathered",
        CharacterMade = "character.made",
        CharacterFelled = "character.felled",
        CharacterKnockedOut = "character.knocked_out",
        CombatWeapon = "combat.weapon",
        CombatStyle = "combat.style",
        CombatGunStyle = "combat.gun_style",
        CombatRetaliate = "combat.retaliate",
        JournalFilter = "journal.filter",
        JournalOrder = "journal.order",
        JournalQuests = "journal.quests",
        AbilitiesBook = "abilities.book",
        MessagesLines = "messages.lines",
        BankSlots = "bank.slots",
        ShopSlots = "shop.slots",
        ShopName = "shop.name",
        ShopPicked = "shop.picked",
        ShopExamine = "shop.examine",
        ShopRefusal = "shop.refusal",
        ShopEach = "shop.each",
        ShopTotal = "shop.total",
        ShopMoney = "shop.money",
        TradeMine = "trade.mine",
        TradeTheirs = "trade.theirs",
        TradeTitle = "trade.title",
        TradeTheirName = "trade.their_name",
        TradeStatus = "trade.status",
        TradeWarning = "trade.warning",
        TradeMyValue = "trade.my_value",
        TradeTheirValue = "trade.their_value",
        ExchangeOffers = "exchange.offers",
        ExchangeFound = "exchange.found",
        ExchangeSide = "exchange.side",
        ExchangePicked = "exchange.picked",
        ExchangeGoing = "exchange.going",
        ExchangeRefusal = "exchange.refusal",
        ExchangeGuide = "exchange.guide",
        ExchangeTotal = "exchange.total",
        ExchangeMoney = "exchange.money",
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
    /// One of a few.
    Choice,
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
            Intent::ItemAction
            | Intent::Drop
            | Intent::Deposit
            | Intent::Sell
            | Intent::TradeOffer => Role::Menu(Data::InventorySlots),
            Intent::TradeWithdraw => Role::Menu(Data::TradeMine),
            Intent::Withdraw | Intent::BankEquip => Role::Menu(Data::BankSlots),
            Intent::DepositWorn | Intent::Unequip => Role::Menu(Data::EquipmentSlots),
            Intent::DepositAll => Role::Button,
            Intent::Buy => Role::Menu(Data::ShopSlots),
            Intent::BankClose
            | Intent::ShopClose
            | Intent::TradeDecline
            | Intent::ExchangeClose => Role::OnClose,
        }
    }

    pub fn takes_amount(self) -> bool {
        matches!(
            self,
            Intent::Withdraw
                | Intent::Deposit
                | Intent::Buy
                | Intent::Sell
                | Intent::TradeOffer
                | Intent::TradeWithdraw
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
            | Data::ShopSlots
            | Data::TradeMine
            | Data::TradeTheirs => Sort::Items,
            Data::ImplantsLoad
            | Data::ImplantsCharge
            | Data::SkillsHealth
            | Data::SkillsTotal
            | Data::CharacterLevel
            | Data::CharacterHealth
            | Data::CharacterMaxHit
            | Data::CharacterAccuracy
            | Data::CharacterArmour
            | Data::CharacterPlaytime
            | Data::CharacterGathered
            | Data::CharacterMade
            | Data::CharacterFelled
            | Data::CharacterKnockedOut
            | Data::CombatWeapon
            | Data::ShopName
            | Data::ShopPicked
            | Data::ShopExamine
            | Data::ShopRefusal
            | Data::TradeTitle
            | Data::TradeTheirName
            | Data::TradeStatus
            | Data::TradeWarning
            | Data::ExchangePicked
            | Data::ExchangeGoing
            | Data::ExchangeRefusal => Sort::Words,
            Data::CombatStyle
            | Data::CombatGunStyle
            | Data::CombatRetaliate
            | Data::JournalFilter
            | Data::JournalOrder
            | Data::ExchangeSide => Sort::Choice,
            Data::SkillsTiles
            | Data::SkillsLadder
            | Data::JournalQuests
            | Data::AbilitiesBook
            | Data::MessagesLines
            | Data::ExchangeOffers
            | Data::ExchangeFound => Sort::List,
            Data::ShopEach
            | Data::ShopTotal
            | Data::ShopMoney
            | Data::TradeMyValue
            | Data::TradeTheirValue
            | Data::ExchangeGuide
            | Data::ExchangeTotal
            | Data::ExchangeMoney => Sort::Price,
        }
    }

    /// How many there are to choose from, in the game's order.
    pub fn choices(self) -> usize {
        match self {
            Data::CombatStyle | Data::JournalFilter => 4,
            Data::CombatGunStyle => 3,
            Data::CombatRetaliate | Data::JournalOrder | Data::ExchangeSide => 2,
            _ => 0,
        }
    }

    /// The character's container whose slots these are, if they are one's.
    pub fn container(self) -> Option<&'static str> {
        match self {
            // What is offered in a trade shows where it sits in its owner's inventory.
            Data::InventorySlots | Data::TradeMine | Data::TradeTheirs => Some(INVENTORY),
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
