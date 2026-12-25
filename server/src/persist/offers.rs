//! What one character has at the Exchange, as it is stored: one row apart from the character snapshot, because offers
//! fill while their owner is away. The world's book holds the same offers (`world/exchange/book.rs`).

use serde::{Deserialize, Serialize};

/// The shape of the stored JSON. Bump it and migrate when it changes (`docs/design/persistence.md`).
pub const OFFERS_SCHEMA: u32 = 1;

/// One offer: goods or Scrip held in escrow, and what has come of it and waits to be collected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub buying: bool,
    pub item: u32,
    /// Asked or bid for one.
    pub price: u32,
    pub quantity: u32,
    pub traded: u32,
    /// Its age: a smaller number was placed earlier.
    pub order: u64,
    /// Goods waiting to be collected.
    pub items: u32,
    /// Scrip waiting to be collected.
    pub scrip: u64,
    /// Called off: nothing more trades.
    pub off: bool,
}

impl Offer {
    /// Still looking for somebody.
    pub fn open(&self) -> bool {
        !self.off && self.traded < self.quantity
    }

    /// How many are still to trade; none once it is over.
    pub fn left(&self) -> u32 {
        if self.off {
            0
        } else {
            self.quantity.saturating_sub(self.traded)
        }
    }

    /// Over, with nothing left in it.
    pub fn spent(&self) -> bool {
        !self.open() && self.items == 0 && self.scrip == 0
    }
}

/// Something bought, still counting against the buying limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredBought {
    pub item: u32,
    pub count: u32,
    /// Ticks of world time until it no longer counts: the world's tick starts at none every time it runs.
    pub left: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OffersSnapshot {
    /// By offer slot.
    pub offers: Vec<(u8, Offer)>,
    pub bought: Vec<StoredBought>,
}

/// One trade the Exchange made, as it is logged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeRecord {
    pub tick: u64,
    pub item: u32,
    pub count: u32,
    /// For one.
    pub price: u32,
    pub buyer: i64,
    pub seller: i64,
}

/// Everything the Exchange had stored, for a server to start from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredExchange {
    /// By character id.
    pub offers: Vec<(i64, OffersSnapshot)>,
    /// The last trades of each item, `(item, count, price)`, oldest first.
    pub trades: Vec<(u32, u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OffersError {
    #[error("offers were written by a newer version (schema {0})")]
    FromFuture(u32),
    #[error("offers are corrupt: {0}")]
    Corrupt(String),
}

impl OffersSnapshot {
    /// # Panics
    /// Never: numbers, flags and lists always serialise.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("offers serialise")
    }

    pub fn from_stored(version: u32, data: &str) -> Result<Self, OffersError> {
        if version > OFFERS_SCHEMA {
            return Err(OffersError::FromFuture(version));
        }
        if version != OFFERS_SCHEMA {
            return Err(OffersError::Corrupt(format!("unknown schema {version}")));
        }
        serde_json::from_str(data).map_err(|e| OffersError::Corrupt(e.to_string()))
    }
}
