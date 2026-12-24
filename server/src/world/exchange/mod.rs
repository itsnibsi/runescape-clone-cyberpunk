//! The Exchange: offers left with a clerk, matched whether or not anyone is there (`docs/design/economy.md`). The book
//! is pure (`book.rs`); here is the part that knows the world: what leaves and enters a pack, who is told, and what is
//! saved with what.
//!
//! What must be on disk together is queued together. Placing and collecting write the character and their offers in
//! one transaction; a trade changes two people's offers, and their saves name each other (`SaveRequest::with`).

pub mod book;
#[cfg(test)]
mod book_tests;

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use crate::persist::offers::{StoredExchange, TradeRecord};
use crate::persist::{AuditEntry, SaveRequest};
use book::{Book, Fill, NewOffer, Prices, Refused};
use shared::exchange::Rules;
use shared::inventory::{Container, MAX_STACK};
use shared::protocol::{ExchangeOffer, ServerMessage};
use std::collections::{BTreeMap, BTreeSet};

const NOT_TAKEN: &str = "The clerk will not take that.";
const NOT_NOW: &str = "You can't do that just now.";
const NOBODY_ELSE: &str =
    "The clerk says: \"You're the only one trading on this line. It can wait. So can you.\"";

/// The book and what things have gone for, and whose offers changed since they were last shown.
#[derive(Debug, Default)]
pub(super) struct Market {
    book: Book,
    prices: Prices,
    /// By character id.
    changed: BTreeSet<i64>,
}

impl World {
    /// Take up what was stored, before anyone is let in.
    pub fn load_exchange(&mut self, stored: &StoredExchange) {
        let keep = self.cfg.exchange.as_ref().map_or(0, |r| r.price_trades);
        for (owner, offers) in &stored.offers {
            self.exchange.book.restore(*owner, offers, self.tick);
        }
        for &(item, count, price) in &stored.trades {
            self.exchange.prices.record(item, count, price, keep);
        }
        self.retire_offers();
    }

    pub(crate) fn exchange_is_empty(&self) -> bool {
        self.exchange.book.owners().next().is_none()
    }

    /// Call off the offers in what may no longer be traded: their goods wait to be collected.
    pub(super) fn retire_offers(&mut self) {
        let (info, currency) = (&self.item_info, self.currency);
        let gone = (self.exchange.book)
            .retire(|item| item != currency && info.get(&item).is_some_and(|i| i.tradeable));
        let owners: BTreeSet<i64> = gone.iter().map(|&(owner, _)| owner).collect();
        for owner in owners {
            let save = self.offers_save(owner);
            self.saves.push(save);
            self.exchange.changed.insert(owner);
        }
    }

    /// Nothing but what `owner` has at the Exchange, to be written.
    fn offers_save(&self, owner: i64) -> SaveRequest {
        SaveRequest {
            character_id: owner,
            offers: Some(self.exchange.book.snapshot(owner, self.tick)),
            ..SaveRequest::default()
        }
    }

    pub(super) fn saves_of_limits(&self) -> impl Iterator<Item = SaveRequest> + '_ {
        let owners = self.exchange.book.owners_with_limits(self.tick);
        owners.map(|owner| self.offers_save(owner))
    }

    fn title(&self, item: u32) -> &str {
        self.item_titles
            .get(&item)
            .map_or("something", String::as_str)
    }

    /// The buying limit of each item, by its value.
    fn limits(&self, rules: &Rules) -> impl Fn(u32) -> u32 + use<> {
        let limits: BTreeMap<u32, u32> = (self.item_info.iter())
            .map(|(&item, info)| (item, rules.limit_for(info.value)))
            .collect();
        move |item| limits.get(&item).copied().unwrap_or(0)
    }

    /// The player has reached a clerk. False if there is no Exchange.
    pub(super) fn open_exchange(&mut self, id: PlayerId, out: &mut Vec<Outbound>) -> bool {
        if self.cfg.exchange.is_none() {
            return false;
        }
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        player.exchange_open = true;
        let me = player.character_id;
        let alone = self.players.len() == 1
            && !(self.exchange.book.owners())
                .any(|o| o != me && self.exchange.book.offers(o).any(|(_, o)| o.open()));
        if alone && let Some(player) = self.players.get(&id) {
            tell(player, NOBODY_ELSE, out);
        }
        true
    }

    pub(super) fn exchange_close(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            // The client has closed it already, so there is nothing to tell.
            player.exchange_open = false;
            player.exchange_told = false;
        }
    }

    /// The character at the window, if it is open and they are fit to use it; told why not otherwise.
    fn at_the_clerk(&self, id: PlayerId, out: &mut Vec<Outbound>) -> Option<i64> {
        let player = self.players.get(&id).filter(|p| p.exchange_open)?;
        if !self.fit_for_business(player) {
            tell(player, NOT_NOW, out);
            return None;
        }
        Some(player.character_id)
    }

    /// `ExchangePlace`: take what the offer needs out of the pack, put it in the book and save both.
    pub(super) fn exchange_place(&mut self, id: PlayerId, new: NewOffer, out: &mut Vec<Outbound>) {
        let Some(owner) = self.at_the_clerk(id, out) else {
            return;
        };
        let (Some(rules), Some(player)) = (self.cfg.exchange.clone(), self.players.get(&id)) else {
            return;
        };
        let traded = self.item_info.get(&new.item).is_some_and(|i| i.tradeable);
        if !traded || new.item == self.currency {
            return tell(player, NOT_TAKEN, out);
        }
        if let Err(why) = self.exchange.book.check(owner, new, &rules) {
            let text = match why {
                Refused::NoSlot => "There is no such offer slot.",
                Refused::SlotTaken => "That offer slot is taken.",
                Refused::Nothing => "Say how many, and at what price.",
                Refused::TooDear => "That comes to more Scrip than there is room for anywhere.",
            };
            return tell(player, text, out);
        }
        // What leaves the pack: the Scrip for all of it at the price bid, or the goods.
        let (item, amount) = if new.buying {
            let all = book::total(new.price, new.quantity);
            (self.currency, u32::try_from(all).unwrap_or(MAX_STACK))
        } else {
            (new.item, new.quantity)
        };
        let Some(pack) = without(&player.inventory, item, amount) else {
            let text = if new.buying {
                "You don't have that much Scrip."
            } else {
                "You don't have that many."
            };
            return tell(player, text, out);
        };
        let limit_of = self.limits(&rules);
        let placed = (self.exchange.book).place(owner, new, self.tick, &rules, &limit_of);
        let (Ok(fills), Some(player)) = (placed, self.players.get_mut(&id)) else {
            return;
        };
        player.inventory = pack;
        player.inventory_dirty = true;
        let mut save = save_of(player);
        save.audit.push(AuditEntry {
            tick: self.tick,
            character_id: Some(owner),
            item,
            count: -i64::from(amount),
            reason: "exchange_place",
        });
        self.exchange.changed.insert(owner);
        self.settle(Some(save), &fills, &rules, out);
    }

    /// Queue the saves of a change to the book, `first` being the save of whoever brought it about, and tell those
    /// who are in the world what traded.
    fn settle(
        &mut self,
        first: Option<SaveRequest>,
        fills: &[Fill],
        rules: &Rules,
        out: &mut Vec<Outbound>,
    ) {
        // Every save names the first, which makes them all one transaction.
        let anchor =
            (first.as_ref().map(|s| s.character_id)).or_else(|| fills.first().map(|f| f.buyer));
        let Some(anchor) = anchor else {
            return;
        };
        let mut saves: BTreeMap<i64, SaveRequest> = BTreeMap::new();
        let mut trades = Vec::new();
        let mut taxes: BTreeMap<i64, u64> = BTreeMap::new();
        // By owner and offer slot: what traded, for one message each.
        let mut said: BTreeMap<(i64, u8), (bool, u32, u32)> = BTreeMap::new();
        for fill in fills {
            self.exchange
                .prices
                .record(fill.item, fill.count, fill.price, rules.price_trades);
            trades.push(TradeRecord {
                tick: self.tick,
                item: fill.item,
                count: fill.count,
                price: fill.price,
                buyer: fill.buyer,
                seller: fill.seller,
            });
            *taxes.entry(fill.seller).or_default() += fill.tax;
            for (owner, slot, buying) in [
                (fill.buyer, fill.buyer_slot, true),
                (fill.seller, fill.seller_slot, false),
            ] {
                let told = said.entry((owner, slot)).or_insert((buying, fill.item, 0));
                told.2 = told.2.saturating_add(fill.count);
                self.exchange.changed.insert(owner);
            }
        }
        let owners: BTreeSet<i64> = (said.keys().map(|&(owner, _)| owner))
            .chain([anchor])
            .collect();
        let had_first = first.is_some();
        if let Some(save) = first {
            saves.insert(anchor, save);
        }
        for owner in owners {
            let offers = self.exchange.book.snapshot(owner, self.tick);
            let save = saves.entry(owner).or_insert_with(|| SaveRequest {
                character_id: owner,
                ..SaveRequest::default()
            });
            save.offers = Some(offers);
            // The first is bound by the others naming it.
            save.with = (owner != anchor).then_some(anchor);
            if let Some(&tax) = taxes.get(&owner).filter(|&&t| t > 0) {
                save.audit.push(AuditEntry {
                    tick: self.tick,
                    // Destroyed out of the offer: it was never in anybody's hands.
                    character_id: None,
                    item: self.currency,
                    count: -shared::numeric::sat_i64(tax),
                    reason: "exchange_tax",
                });
            }
        }
        if let Some(save) = saves.get_mut(&anchor) {
            save.trades = trades;
        }
        // The first goes first, so that the queue has it when the others name it.
        if had_first && let Some(save) = saves.remove(&anchor) {
            self.saves.push(save);
        }
        self.saves.extend(saves.into_values());
        for ((owner, slot), (buying, item, count)) in said {
            let Some(player) = self.players.values().find(|p| p.character_id == owner) else {
                continue;
            };
            let (did, name) = (if buying { "bought" } else { "sold" }, self.title(item));
            let done = self.exchange.book.offer(owner, slot);
            let tail = match done {
                Some(o) if !o.open() => " That offer is complete.",
                _ => "",
            };
            let text = format!("Exchange: you {did} {count} x {name}.{tail}");
            tell(player, text, out);
        }
    }

    /// `ExchangeCancel`.
    pub(super) fn exchange_cancel(&mut self, id: PlayerId, slot: u8, out: &mut Vec<Outbound>) {
        let Some(owner) = self.at_the_clerk(id, out) else {
            return;
        };
        if self.exchange.book.cancel(owner, slot) {
            let save = self.offers_save(owner);
            self.saves.push(save);
            self.exchange.changed.insert(owner);
        }
    }

    /// `ExchangeCollect`: as much of what waits as the pack takes, the Scrip first.
    pub(super) fn exchange_collect(&mut self, id: PlayerId, slot: u8, out: &mut Vec<Outbound>) {
        let Some(owner) = self.at_the_clerk(id, out) else {
            return;
        };
        let Some(offer) = self.exchange.book.offer(owner, slot) else {
            return;
        };
        if offer.items == 0 && offer.scrip == 0 {
            return;
        }
        let currency = self.currency;
        // Something retired since is not known to stack.
        let stacks = self.item_info.get(&offer.item).is_some_and(|i| i.stackable);
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let mut pack = player.inventory.clone();
        let room = pack.room_for(currency, true);
        let scrip = u32::try_from(offer.scrip).unwrap_or(u32::MAX).min(room);
        let scrip = if scrip > 0 && pack.add(currency, scrip, true) {
            scrip
        } else {
            0
        };
        let items = offer.items.min(pack.room_for(offer.item, stacks));
        let items = if items > 0 && pack.add(offer.item, items, stacks) {
            items
        } else {
            0
        };
        if scrip == 0 && items == 0 {
            return tell(player, "You have no room for that.", out);
        }
        let short = items < offer.items || u64::from(scrip) < offer.scrip;
        if short {
            tell(player, "The rest waits until you have room.", out);
        }
        self.exchange
            .book
            .take(owner, slot, items, u64::from(scrip));
        player.inventory = pack;
        player.inventory_dirty = true;
        let mut save = save_of(player);
        let got = [(currency, scrip), (offer.item, items)];
        let tick = self.tick;
        save.audit = (got.iter())
            .filter(|&&(_, count)| count > 0)
            .map(|&(item, count)| AuditEntry {
                tick,
                character_id: Some(owner),
                item,
                count: i64::from(count),
                reason: "exchange_collect",
            })
            .collect();
        save.offers = Some(self.exchange.book.snapshot(owner, tick));
        self.saves.push(save);
        self.exchange.changed.insert(owner);
    }

    /// `ExchangeAsk`: what an item has been going for.
    pub(super) fn exchange_ask(&mut self, id: PlayerId, item: u32, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id).filter(|p| p.exchange_open) else {
            return;
        };
        let (Some(rules), Some(info)) = (&self.cfg.exchange, self.item_info.get(&item)) else {
            return;
        };
        if !info.tradeable || item == self.currency {
            return tell(player, NOT_TAKEN, out);
        }
        let going = self.exchange.prices.going(item, info.value);
        out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::ExchangePrices {
                item,
                guide: going.guide,
                last: going.last,
                volume: going.volume,
                limit: rules.limit_for(info.value),
                bought: self
                    .exchange
                    .book
                    .bought(player.character_id, item, self.tick),
            },
        });
    }

    /// Once a minute, forget what no longer counts against a buying limit, and let those offers trade again.
    pub(super) fn stage_exchange(&mut self, out: &mut Vec<Outbound>) {
        if !self.tick.is_multiple_of(book::BOUGHT_STEP_TICKS)
            || !self.exchange.book.expire(self.tick)
        {
            return;
        }
        let Some(rules) = self.cfg.exchange.clone() else {
            return;
        };
        let limit_of = self.limits(&rules);
        let fills = self.exchange.book.rematch(self.tick, &rules, &limit_of);
        self.settle(None, &fills, &rules, out);
    }

    /// Stage 8: tell each player whose Exchange opened, closed or changed.
    pub(super) fn stage_exchange_views(&mut self, out: &mut Vec<Outbound>) {
        let changed = std::mem::take(&mut self.exchange.changed);
        let slots = self.cfg.exchange.as_ref().map_or(0, |r| r.slots);
        for player in self.players.values_mut() {
            let offers = || shown(&self.exchange.book, player.character_id);
            let msg = match (player.exchange_told, player.exchange_open) {
                (false, true) => ServerMessage::ExchangeOpened {
                    slots,
                    offers: offers(),
                },
                (true, false) => ServerMessage::ExchangeClosed,
                (true, true) if changed.contains(&player.character_id) => {
                    ServerMessage::Exchange { offers: offers() }
                }
                _ => continue,
            };
            player.exchange_told = player.exchange_open;
            out.push(Outbound {
                conn: player.conn,
                msg,
            });
        }
    }

    pub(super) fn exchange_digest(&self) -> Vec<u64> {
        // Nothing while nobody has ever used it, so that a world without is digested as before.
        if self.exchange.book == Book::default() {
            return Vec::new();
        }
        self.exchange.book.digest()
    }
}

/// `owner`'s offers as they are sent.
fn shown(book: &Book, owner: i64) -> Vec<ExchangeOffer> {
    book.offers(owner)
        .map(|(slot, o)| ExchangeOffer {
            slot,
            buying: o.buying,
            item: o.item,
            price: o.price,
            quantity: o.quantity,
            traded: o.traded,
            items: o.items,
            scrip: o.scrip,
            off: o.off,
        })
        .collect()
}

/// The pack with `amount` of `item` gone from it, or `None` if it does not hold that many.
fn without(pack: &Container, item: u32, amount: u32) -> Option<Container> {
    let mut after = pack.clone();
    let mut left = amount;
    for slot in 0..after.size() {
        if after.get(slot).is_some_and(|s| s.item == item) {
            left -= after.remove(slot, left);
        }
    }
    (left == 0).then_some(after)
}

#[cfg(test)]
impl World {
    pub(super) fn exchange_offer(
        &self,
        owner: i64,
        slot: u8,
    ) -> Option<crate::persist::offers::Offer> {
        self.exchange.book.offer(owner, slot)
    }
}
