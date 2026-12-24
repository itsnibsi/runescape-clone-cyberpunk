//! What a menu offers for one slot, and the message each intent becomes: decided once, for every client.

use super::{Action, Choice, Condition, Entry, Intent, Press, Widget, Window};
use crate::protocol::ClientMessage;

/// The slot a menu is asked for, and what the window shows.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub slot: u8,
    pub item: u32,
    /// The item's own actions ("Wear", "Eat").
    pub actions: &'a [String],
    /// Whether it has a gear slot.
    pub wearable: bool,
    /// Whether a shop would buy it.
    pub sellable: bool,
    /// Each `amount` node with the amount picked in it.
    pub amounts: &'a [(String, u32)],
    /// The pages on show.
    pub shown: &'a [String],
}

/// What an intent is about. Each names the ones it needs; the rest stay empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub slot: Option<u8>,
    pub item: Option<u32>,
    pub amount: Option<u32>,
    pub from: Option<u8>,
    pub to: Option<u8>,
    pub worn: Option<bool>,
    pub action: Option<String>,
}

/// One line of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The words before the item's name. Empty for what the client does: it has its own.
    pub verb: String,
    pub does: Does,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    Send {
        intent: Intent,
        args: Args,
        /// The `amount` node that asks the player to type the amount first.
        typed_in: Option<String>,
    },
    Client(Action),
}

/// What the slots `node` offer for the item in one of them, the left click's choice first.
pub fn resolve_menu(window: &Window, node: &str, asked: &Asked<'_>) -> Vec<Offer> {
    let Some(Widget::Slots(slots)) = window.nodes.get(node).map(|n| &n.widget) else {
        return Vec::new();
    };
    let (mut first, mut rest) = (Vec::new(), Vec::new());
    for entry in &slots.menu {
        let wanted = match entry.when {
            Some(Condition::Wearable) => asked.wearable,
            Some(Condition::Sellable) => asked.sellable,
            None => true,
        };
        if !wanted {
            continue;
        }
        let leads = entry
            .first_when_shown
            .as_ref()
            .is_some_and(|page| asked.shown.contains(page));
        let to = if leads { &mut first } else { &mut rest };
        to.extend(offers(window, entry, asked));
    }
    first.extend(rest);
    first
}

fn offers(window: &Window, entry: &Entry, asked: &Asked<'_>) -> Vec<Offer> {
    let intent = match entry.press {
        Press::Do(action) => {
            return vec![Offer {
                verb: String::new(),
                does: Does::Client(action),
            }];
        }
        Press::Intent { intent, .. } => intent,
    };
    let args = Args {
        slot: Some(asked.slot),
        item: Some(asked.item),
        ..Args::default()
    };
    let send = |verb: String, args: Args, typed_in: Option<String>| Offer {
        verb,
        does: Does::Send {
            intent,
            args,
            typed_in,
        },
    };
    if intent.names_action() {
        // The bank puts on; only a carried item has a line for each thing it can do.
        let actions = match intent {
            Intent::ItemAction => asked.actions,
            _ => asked.actions.get(..1).unwrap_or_default(),
        };
        return actions
            .iter()
            .map(|action| {
                let args = Args {
                    action: Some(action.clone()),
                    ..args.clone()
                };
                send(entry.verb.replace("{action}", action), args, None)
            })
            .collect();
    }
    let Some(node) = &entry.amounts else {
        return vec![send(entry.verb.clone(), args, None)];
    };
    let picked = asked.amounts.iter().find(|(name, _)| name == node);
    let mut amounts: Vec<u32> = picked.iter().map(|(_, amount)| *amount).collect();
    if let Some(Widget::Amount { choices, .. } | Widget::Quantity { choices, .. }) =
        window.nodes.get(node).map(|n| &n.widget)
    {
        let others = choices.iter().map(|choice| choice.amount());
        amounts.extend(others.filter(|n| picked.is_none_or(|(_, p)| p != n)));
    }
    let mut offers: Vec<Offer> = amounts
        .into_iter()
        .map(|amount| {
            let word = match amount {
                u32::MAX => "All".to_string(),
                n => n.to_string(),
            };
            let args = Args {
                amount: Some(amount),
                ..args.clone()
            };
            send(format!("{} {word}", entry.verb), args, None)
        })
        .collect();
    offers.push(send(format!("{} X…", entry.verb), args, Some(node.clone())));
    offers
}

impl Choice {
    /// As the server reads it: the most there can be is all.
    pub fn amount(self) -> u32 {
        match self {
            Choice::Count(count) => count,
            Choice::All => u32::MAX,
        }
    }
}

impl Intent {
    /// What is sent for it, or `None` if `args` lacks something it needs.
    pub fn message(self, args: &Args) -> Option<ClientMessage> {
        Some(match self {
            Intent::MoveItem => ClientMessage::MoveItem {
                from: args.from?,
                to: args.to?,
            },
            Intent::BankMove => ClientMessage::BankMove {
                from: args.from?,
                to: args.to?,
                item: args.item?,
            },
            Intent::ItemAction => {
                let slot = args.slot?;
                match args.action.as_deref()? {
                    "Eat" => ClientMessage::Eat { slot },
                    "Charge" => ClientMessage::UseCell { slot },
                    _ => ClientMessage::Equip { slot },
                }
            }
            Intent::Drop => ClientMessage::DropItem { slot: args.slot? },
            Intent::Unequip => ClientMessage::Unequip { slot: args.slot? },
            Intent::Withdraw => ClientMessage::Withdraw {
                slot: args.slot?,
                item: args.item?,
                amount: args.amount?,
            },
            Intent::BankEquip => ClientMessage::BankEquip {
                slot: args.slot?,
                item: args.item?,
            },
            Intent::Deposit => ClientMessage::Deposit {
                slot: args.slot?,
                amount: args.amount?,
            },
            Intent::DepositWorn => ClientMessage::DepositWorn { slot: args.slot? },
            Intent::DepositAll => ClientMessage::DepositAll { worn: args.worn? },
            Intent::BankClose => ClientMessage::BankClose,
            Intent::Buy => ClientMessage::Buy {
                slot: args.slot?,
                item: args.item?,
                amount: args.amount?,
            },
            Intent::Sell => ClientMessage::Sell {
                slot: args.slot?,
                item: args.item?,
                amount: args.amount?,
            },
            Intent::ShopClose => ClientMessage::ShopClose,
            Intent::TradeOffer => ClientMessage::TradeOffer {
                slot: args.slot?,
                item: args.item?,
                amount: args.amount?,
            },
            Intent::TradeWithdraw => ClientMessage::TradeWithdraw {
                slot: args.slot?,
                item: args.item?,
                amount: args.amount?,
            },
            Intent::TradeDecline => ClientMessage::TradeDecline,
            Intent::ExchangeClose => ClientMessage::ExchangeClose,
        })
    }
}
