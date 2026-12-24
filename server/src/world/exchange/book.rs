//! The Exchange's book: everyone's offers, how they meet, the tax, the buying limits and the prices things went for.
//! Pure: no world, clock or randomness (the time, in ticks, is passed in), whole numbers only, and every collection
//! is ordered, so the same calls give the same book.
//!
//! An offer holds in escrow what it may still hand over: the goods left to sell, or the Scrip for all that is left to
//! buy at the bid price. A trade moves them across into what waits to be collected, and destroys the tax; nothing
//! else makes or unmakes anything.

use crate::persist::offers::{Offer, OffersSnapshot, StoredBought};
use shared::exchange::Rules;
use shared::inventory::MAX_STACK;
use std::collections::{BTreeMap, VecDeque};

/// What a buying limit remembers is rounded up to whole minutes, so that it stays short.
pub const BOUGHT_STEP_TICKS: u64 = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bought {
    item: u32,
    count: u32,
    /// The tick from which it no longer counts.
    until: u64,
}

/// What one character has at the Exchange.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Holdings {
    offers: BTreeMap<u8, Offer>,
    bought: Vec<Bought>,
}

/// An offer to be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewOffer {
    pub slot: u8,
    pub buying: bool,
    pub item: u32,
    pub price: u32,
    pub quantity: u32,
}

/// Why an offer could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No such offer slot.
    NoSlot,
    SlotTaken,
    /// No price, or no quantity.
    Nothing,
    /// The total passes the most Scrip there can be in one place.
    TooDear,
}

/// One trade between two offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    pub item: u32,
    pub count: u32,
    /// For one.
    pub price: u32,
    pub tax: u64,
    pub buyer: i64,
    pub buyer_slot: u8,
    pub seller: i64,
    pub seller_slot: u8,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Book {
    owners: BTreeMap<i64, Holdings>,
    /// The age the next offer gets.
    next_order: u64,
}

impl Book {
    /// Put an owner's stored offers back, `now` being the tick they are read on.
    pub fn restore(&mut self, owner: i64, stored: &OffersSnapshot, now: u64) {
        let bought = (stored.bought.iter())
            .filter(|b| b.left > 0)
            .map(|b| Bought {
                item: b.item,
                count: b.count,
                until: round_up(now.saturating_add(b.left)),
            })
            .collect();
        for (_, offer) in &stored.offers {
            self.next_order = self.next_order.max(offer.order.saturating_add(1));
        }
        let offers = stored.offers.iter().copied().collect();
        self.owners.insert(owner, Holdings { offers, bought });
    }

    /// What to store for `owner`, as of `now`.
    pub fn snapshot(&self, owner: i64, now: u64) -> OffersSnapshot {
        let Some(held) = self.owners.get(&owner) else {
            return OffersSnapshot::default();
        };
        OffersSnapshot {
            offers: held.offers.iter().map(|(&slot, &o)| (slot, o)).collect(),
            bought: (held.bought.iter())
                .filter(|b| b.until > now)
                .map(|b| StoredBought {
                    item: b.item,
                    count: b.count,
                    left: b.until - now,
                })
                .collect(),
        }
    }

    pub fn offer(&self, owner: i64, slot: u8) -> Option<Offer> {
        self.owners.get(&owner)?.offers.get(&slot).copied()
    }

    /// `owner`'s offers, by slot.
    pub fn offers(&self, owner: i64) -> impl Iterator<Item = (u8, Offer)> + '_ {
        let held = self.owners.get(&owner).into_iter();
        held.flat_map(|h| h.offers.iter().map(|(&slot, &o)| (slot, o)))
    }

    /// Everyone with something in the book.
    pub fn owners(&self) -> impl Iterator<Item = i64> + '_ {
        self.owners.keys().copied()
    }

    /// Whether anyone has a buying limit still running, which only a save remembers.
    pub fn owners_with_limits(&self, now: u64) -> impl Iterator<Item = i64> + '_ {
        let running = move |h: &Holdings| h.bought.iter().any(|b| b.until > now);
        (self.owners.iter())
            .filter(move |(_, h)| running(h))
            .map(|(&owner, _)| owner)
    }

    /// How many of `item` count against `owner`'s buying limit at `now`.
    pub fn bought(&self, owner: i64, item: u32, now: u64) -> u32 {
        let held = self.owners.get(&owner).into_iter();
        held.flat_map(|h| &h.bought)
            .filter(|b| b.item == item && b.until > now)
            .fold(0, |sum, b| sum.saturating_add(b.count))
    }

    /// Make an offer and trade it as far as it goes. The goods or the Scrip for it have already been taken.
    /// `limit_of` is the buying limit of an item.
    pub fn place(
        &mut self,
        owner: i64,
        new: NewOffer,
        now: u64,
        rules: &Rules,
        limit_of: &impl Fn(u32) -> u32,
    ) -> Result<Vec<Fill>, Refused> {
        self.check(owner, new, rules)?;
        let order = self.next_order;
        self.next_order = order.saturating_add(1);
        let offer = Offer {
            buying: new.buying,
            item: new.item,
            price: new.price,
            quantity: new.quantity,
            traded: 0,
            order,
            items: 0,
            scrip: 0,
            off: false,
        };
        let held = self.owners.entry(owner).or_default();
        held.offers.insert(new.slot, offer);
        let mut fills = Vec::new();
        self.seek(owner, new.slot, now, rules, limit_of, &mut fills);
        Ok(fills)
    }

    /// Whether `owner` may make this offer.
    pub fn check(&self, owner: i64, new: NewOffer, rules: &Rules) -> Result<(), Refused> {
        if new.slot >= rules.slots {
            Err(Refused::NoSlot)
        } else if self.offer(owner, new.slot).is_some() {
            Err(Refused::SlotTaken)
        } else if new.price == 0 || new.quantity == 0 {
            Err(Refused::Nothing)
        } else if total(new.price, new.quantity) > u64::from(MAX_STACK) {
            Err(Refused::TooDear)
        } else {
            Ok(())
        }
    }

    /// Call an offer off: what it still held waits to be collected. False if it was not open.
    pub fn cancel(&mut self, owner: i64, slot: u8) -> bool {
        let offer = (self.owners.get_mut(&owner)).and_then(|h| h.offers.get_mut(&slot));
        let Some(offer) = offer.filter(|o| o.open()) else {
            return false;
        };
        let left = offer.left();
        if offer.buying {
            offer.scrip = offer.scrip.saturating_add(total(offer.price, left));
        } else {
            offer.items = offer.items.saturating_add(left);
        }
        offer.off = true;
        true
    }

    /// Take out up to `items` and `scrip` of what waits in an offer; one that is over and empty is gone. Returns how
    /// much came out.
    pub fn take(&mut self, owner: i64, slot: u8, items: u32, scrip: u64) -> (u32, u64) {
        let Some(held) = self.owners.get_mut(&owner) else {
            return (0, 0);
        };
        let Some(offer) = held.offers.get_mut(&slot) else {
            return (0, 0);
        };
        let (items, scrip) = (items.min(offer.items), scrip.min(offer.scrip));
        offer.items -= items;
        offer.scrip -= scrip;
        if offer.spent() {
            held.offers.remove(&slot);
        }
        (items, scrip)
    }

    /// Call off every open offer in something that may no longer be traded. Returns whose and where.
    pub fn retire(&mut self, traded: impl Fn(u32) -> bool) -> Vec<(i64, u8)> {
        let gone: Vec<(i64, u8)> = (self.open())
            .filter(|(_, _, o)| !traded(o.item))
            .map(|(owner, slot, _)| (owner, slot))
            .collect();
        for &(owner, slot) in &gone {
            self.cancel(owner, slot);
        }
        gone
    }

    fn open(&self) -> impl Iterator<Item = (i64, u8, &Offer)> {
        self.owners.iter().flat_map(|(&owner, held)| {
            let open = held.offers.iter().filter(|(_, o)| o.open());
            open.map(move |(&slot, o)| (owner, slot, o))
        })
    }

    /// Forget what no longer counts against a buying limit. True if anything was forgotten.
    pub fn expire(&mut self, now: u64) -> bool {
        let mut any = false;
        for held in self.owners.values_mut() {
            let before = held.bought.len();
            held.bought.retain(|b| b.until > now);
            any |= held.bought.len() != before;
        }
        self.owners
            .retain(|_, h| !h.offers.is_empty() || !h.bought.is_empty());
        any
    }

    /// Try every open offer again, the oldest first: for when a buying limit lets somebody buy again.
    pub fn rematch(
        &mut self,
        now: u64,
        rules: &Rules,
        limit_of: &impl Fn(u32) -> u32,
    ) -> Vec<Fill> {
        let mut open: Vec<(u64, i64, u8)> = (self.open())
            .map(|(owner, slot, o)| (o.order, owner, slot))
            .collect();
        open.sort_unstable();
        let mut fills = Vec::new();
        for (_, owner, slot) in open {
            self.seek(owner, slot, now, rules, limit_of, &mut fills);
        }
        fills
    }

    /// Trade the offer in `slot` with the best on the other side, and the next, until it is done or nothing suits.
    fn seek(
        &mut self,
        owner: i64,
        slot: u8,
        now: u64,
        rules: &Rules,
        limit_of: &impl Fn(u32) -> u32,
        fills: &mut Vec<Fill>,
    ) {
        while let Some(fill) = self.next_fill(owner, slot, now, rules, limit_of) {
            self.apply(fill, now, rules);
            fills.push(fill);
        }
    }

    /// The trade the offer in `slot` makes next: with the best price on the other side, the oldest first among equals,
    /// at the price of whichever of the two is older.
    fn next_fill(
        &self,
        owner: i64,
        slot: u8,
        now: u64,
        rules: &Rules,
        limit_of: &impl Fn(u32) -> u32,
    ) -> Option<Fill> {
        let mine = self.offer(owner, slot).filter(Offer::open)?;
        let limit = limit_of(mine.item);
        let may_buy = |who: i64| limit.saturating_sub(self.bought(who, mine.item, now));
        if mine.buying && may_buy(owner) == 0 {
            return None;
        }
        let meets = |o: &Offer| {
            let (bid, asked) = if mine.buying {
                (mine.price, o.price)
            } else {
                (o.price, mine.price)
            };
            o.item == mine.item && o.buying != mine.buying && bid >= asked
        };
        // Nobody trades with themself.
        let (other, other_slot, theirs) = (self.open())
            .filter(|&(who, _, o)| who != owner && meets(o))
            .filter(|&(who, _, o)| !o.buying || may_buy(who) > 0)
            .min_by_key(|&(_, _, o)| {
                // The lowest asked for a buyer, the highest bid for a seller.
                let rank = if mine.buying {
                    o.price
                } else {
                    u32::MAX - o.price
                };
                (rank, o.order)
            })?;
        let ((buyer, buyer_slot), (seller, seller_slot)) = if mine.buying {
            ((owner, slot), (other, other_slot))
        } else {
            ((other, other_slot), (owner, slot))
        };
        let count = mine.left().min(theirs.left()).min(may_buy(buyer));
        let price = if mine.order < theirs.order {
            mine.price
        } else {
            theirs.price
        };
        let tax = total(price, count).saturating_mul(u64::from(rules.tax_percent)) / 100;
        (count > 0).then_some(Fill {
            item: mine.item,
            count,
            price,
            tax,
            buyer,
            buyer_slot,
            seller,
            seller_slot,
        })
    }

    fn apply(&mut self, fill: Fill, now: u64, rules: &Rules) {
        if let Some(held) = self.owners.get_mut(&fill.buyer) {
            if let Some(offer) = held.offers.get_mut(&fill.buyer_slot) {
                offer.traded = offer.traded.saturating_add(fill.count);
                offer.items = offer.items.saturating_add(fill.count);
                // What was bid and not asked comes back.
                let change = total(offer.price.saturating_sub(fill.price), fill.count);
                offer.scrip = offer.scrip.saturating_add(change);
            }
            let until = round_up(now.saturating_add(rules.window_ticks()));
            let same = |b: &&mut Bought| b.item == fill.item && b.until == until;
            match held.bought.iter_mut().find(same) {
                Some(entry) => entry.count = entry.count.saturating_add(fill.count),
                None => held.bought.push(Bought {
                    item: fill.item,
                    count: fill.count,
                    until,
                }),
            }
        }
        let offer =
            (self.owners.get_mut(&fill.seller)).and_then(|h| h.offers.get_mut(&fill.seller_slot));
        if let Some(offer) = offer {
            offer.traded = offer.traded.saturating_add(fill.count);
            let pay = total(fill.price, fill.count).saturating_sub(fill.tax);
            offer.scrip = offer.scrip.saturating_add(pay);
        }
    }

    /// Words for the world's digest.
    pub fn digest(&self) -> Vec<u64> {
        let mut words = vec![self.next_order];
        for (&owner, held) in &self.owners {
            words.extend([owner.cast_unsigned(), held.offers.len() as u64]);
            for (&slot, o) in &held.offers {
                words.extend([u64::from(slot), u64::from(o.buying), u64::from(o.item)]);
                words.extend([u64::from(o.price), u64::from(o.quantity)]);
                words.extend([u64::from(o.traded), o.order, u64::from(o.items)]);
                words.extend([o.scrip, u64::from(o.off)]);
            }
            for b in &held.bought {
                words.extend([u64::from(b.item), u64::from(b.count), b.until]);
            }
        }
        words
    }
}

/// What `count` at `price` each comes to.
pub fn total(price: u32, count: u32) -> u64 {
    u64::from(price).saturating_mul(u64::from(count))
}

fn round_up(tick: u64) -> u64 {
    tick.div_ceil(BOUGHT_STEP_TICKS)
        .saturating_mul(BOUGHT_STEP_TICKS)
}

/// What the last trades of each thing went for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Prices {
    /// By item: `(count, price)`, oldest first.
    trades: BTreeMap<u32, VecDeque<(u32, u32)>>,
}

/// How an item has been going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Going {
    /// The average of the last trades, or the item's value until there are any.
    pub guide: u32,
    pub last: Option<u32>,
    /// How many changed hands in those trades.
    pub volume: u64,
}

impl Prices {
    /// Remember a trade, keeping the last `keep`.
    pub fn record(&mut self, item: u32, count: u32, price: u32, keep: u32) {
        let trades = self.trades.entry(item).or_default();
        trades.push_back((count, price));
        while trades.len() > keep as usize {
            trades.pop_front();
        }
    }

    pub fn going(&self, item: u32, value: u32) -> Going {
        let trades = self.trades.get(&item);
        let (mut volume, mut sum) = (0u64, 0u128);
        for &(count, price) in trades.into_iter().flatten() {
            volume = volume.saturating_add(u64::from(count));
            sum += u128::from(count) * u128::from(price);
        }
        let average = (volume > 0).then(|| sum / u128::from(volume));
        Going {
            guide: average.map_or(value, |a| u32::try_from(a).unwrap_or(u32::MAX)),
            last: trades.and_then(|t| t.back()).map(|&(_, price)| price),
            volume,
        }
    }
}
