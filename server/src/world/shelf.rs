//! Shelves: the container a shop keeps its goods in, shared by everyone who looks. Unlike a row of slots, a shop's own
//! line stays at none when sold out and drifts back; whatever else was sold to it is cleared away one at a time.
//! What is bought from and sold to a shelf changes goods and money together or not at all, and saves the character at
//! once with its audit lines.

use super::items::FULL;
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::constants::TICKS_PER_BEAT;
use shared::inventory::{MAX_STACK, SlotItem};
use shared::numeric::sat_u8;
use shared::protocol::LostStack;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::shop::{CLEAR_BEATS, RESTOCK_BEATS, SHOP_SLOTS, buy_back_price, buy_price, sell_price};

const CANNOT_AFFORD: &str = "You can't afford that.";
const POCKETS_FULL: &str = "You can't carry any more Scrip.";

/// One shelf slot.
#[derive(Clone, Debug)]
struct Line {
    item: u32,
    count: u32,
    /// How many the shop keeps of it; 0 for something it was only sold.
    keeps: u32,
    /// When the count next moves one towards `keeps`.
    due: Option<u64>,
}

/// A shop's shelf.
#[derive(Clone, Debug)]
pub(super) struct Shelf {
    /// Who the messages name.
    keeper: String,
    /// Its own lines first, which stay when sold out; then what it has been sold.
    lines: Vec<Line>,
    /// Ticks until a missing one comes back, and until an extra one is cleared away.
    restock: u64,
    clear: u64,
    /// Changed since those looking were last told.
    dirty: bool,
}

impl Shelf {
    /// `times` are `(restock, clear)` beats; `None` is the usual.
    pub(super) fn new(keeper: String, stock: &[(u32, u32)], times: Option<(u32, u32)>) -> Shelf {
        let lines = stock
            .iter()
            .take(SHOP_SLOTS)
            .map(|&(item, count)| Line {
                item,
                count,
                keeps: count,
                due: None,
            })
            .collect();
        let (restock, clear) = times.unwrap_or((RESTOCK_BEATS, CLEAR_BEATS));
        Shelf {
            keeper,
            lines,
            restock: u64::from(restock) * TICKS_PER_BEAT,
            clear: u64::from(clear) * TICKS_PER_BEAT,
            dirty: false,
        }
    }

    fn items(&self) -> Vec<SlotItem> {
        let slots = self.lines.iter().enumerate();
        slots
            .map(|(slot, line)| SlotItem {
                slot: sat_u8(slot),
                item: line.item,
                count: line.count,
            })
            .collect()
    }

    /// For the world's digest.
    pub(super) fn state(&self) -> impl Iterator<Item = u64> + '_ {
        self.lines.iter().flat_map(|l| {
            [
                u64::from(l.item),
                u64::from(l.count),
                l.due.unwrap_or_default(),
            ]
        })
    }

    /// How many are in this slot, if it is this item's.
    fn at(&self, slot: usize, item: u32) -> Option<u32> {
        let line = self.lines.get(slot).filter(|l| l.item == item)?;
        Some(line.count)
    }

    /// How many of this item are on the shelf.
    fn count_of(&self, item: u32) -> u32 {
        let line = self.lines.iter().find(|l| l.item == item);
        line.map_or(0, |l| l.count)
    }

    /// Whether this item has a line, or one could be made for it.
    fn takes(&self, item: u32) -> bool {
        self.lines.len() < SHOP_SLOTS || self.lines.iter().any(|l| l.item == item)
    }

    /// Take `n` from a slot that holds at least that many.
    fn take(&mut self, slot: usize, n: u32, tick: u64) {
        let before = self.lines[slot].count;
        self.lines[slot].count -= n;
        self.changed(slot, before, tick);
        self.tidy();
    }

    /// Put `n` on the line of an item the shelf [`takes`](Self::takes).
    fn put(&mut self, item: u32, n: u32, tick: u64) {
        let at = self.lines.iter().position(|l| l.item == item);
        let at = at.unwrap_or_else(|| {
            self.lines.push(Line {
                item,
                count: 0,
                keeps: 0,
                due: None,
            });
            self.lines.len() - 1
        });
        let before = self.lines[at].count;
        self.lines[at].count += n;
        self.changed(at, before, tick);
    }

    /// Start, keep or stop a line's clock after its count moved from `before`.
    fn changed(&mut self, at: usize, before: u32, tick: u64) {
        let (restock, clear) = (self.restock, self.clear);
        let line = &mut self.lines[at];
        let wait = |count: u32| match count.cmp(&line.keeps) {
            std::cmp::Ordering::Less => Some(restock),
            std::cmp::Ordering::Greater => Some(clear),
            std::cmp::Ordering::Equal => None,
        };
        let now = wait(line.count);
        // Going further the same way does not put off what was already on its way.
        if now != wait(before) || line.due.is_none() {
            line.due = now.map(|w| tick + w);
        }
        self.dirty = true;
    }

    /// Move each line that is due one towards what is kept. The items of those cleared away are returned.
    fn drift(&mut self, tick: u64) -> Vec<u32> {
        let mut cleared = Vec::new();
        for at in 0..self.lines.len() {
            let line = &mut self.lines[at];
            if line.due.is_none_or(|due| tick < due) {
                continue;
            }
            let before = line.count;
            if line.count < line.keeps {
                line.count += 1;
            } else {
                line.count -= 1;
                cleared.push(line.item);
            }
            line.due = None;
            self.changed(at, before, tick);
        }
        self.tidy();
        cleared
    }

    /// Drop the sold-out lines it does not keep.
    fn tidy(&mut self) {
        self.lines.retain(|l| l.count > 0 || l.keeps > 0);
    }
}

/// What a buy-back counter shows someone: what is held for them, as a shelf.
fn held_shelf(lost: &[LostStack]) -> Vec<SlotItem> {
    let shown = lost.iter().take(SHOP_SLOTS).enumerate();
    shown
        .map(|(slot, s)| SlotItem {
            slot: sat_u8(slot),
            item: s.item,
            count: s.count,
        })
        .collect()
}

/// What a trade came to: the audit lines, and why it fell short if it did.
#[derive(Default)]
struct Trade {
    changes: Vec<(u32, i64, &'static str)>,
    problem: Option<String>,
}

impl World {
    /// The player has reached a shopkeeper.
    pub(super) fn open_shop(&mut self, id: PlayerId, shop: u32) {
        if let Some(player) = self.players.get_mut(&id)
            && self.shops.contains_key(&shop)
        {
            player.shop = Some(shop);
        }
    }

    /// One of the shop messages. All but closing are ignored unless a shop is open.
    pub(super) fn shop_intent(
        &mut self,
        id: PlayerId,
        msg: &ClientMessage,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if matches!(msg, ClientMessage::ShopClose) {
            // The client has closed it already, so there is nothing to tell.
            player.shop = None;
            player.shop_told = None;
            return;
        }
        let Some(shop) = player.shop else {
            return;
        };
        let trade = match *msg {
            ClientMessage::Buy { slot, item, amount } if self.buy_backs.contains_key(&shop) => {
                self.buy_back(id, shop, usize::from(slot), item, amount)
            }
            ClientMessage::Sell { .. } if self.buy_backs.contains_key(&shop) => Some(Trade {
                problem: Some("They only sell things back here.".into()),
                ..Trade::default()
            }),
            ClientMessage::Buy { slot, item, amount } => {
                self.buy(id, shop, usize::from(slot), item, amount)
            }
            ClientMessage::Sell { slot, item, amount } => {
                self.sell(id, shop, usize::from(slot), item, amount)
            }
            _ => None,
        };
        let (Some(trade), Some(player)) = (trade, self.players.get_mut(&id)) else {
            return;
        };
        if let Some(text) = trade.problem {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text,
                    speaker: None,
                },
            });
        }
        if trade.changes.is_empty() {
            return;
        }
        player.inventory_dirty = true;
        let mut save = save_of(player);
        let (tick, character) = (self.tick, player.character_id);
        save.audit.extend(
            trade
                .changes
                .iter()
                .map(|&(item, count, reason)| AuditEntry {
                    tick,
                    character_id: Some(character),
                    item,
                    count,
                    reason,
                }),
        );
        self.saves.push(save);
    }

    /// Buy up to `amount` from a shelf slot. `None` for a request that does not match the shelf.
    fn buy(
        &mut self,
        id: PlayerId,
        shop: u32,
        slot: usize,
        item: u32,
        amount: u32,
    ) -> Option<Trade> {
        let currency = self.currency;
        let info = self.item_info.get(&item)?;
        let (price, stackable) = (buy_price(info.value), info.stackable);
        let player = self.players.get_mut(&id)?;
        let shop = self.shops.get_mut(&shop)?;
        let stock = shop.at(slot, item)?;
        if amount == 0 || price == 0 {
            return None;
        }
        let mut trade = Trade::default();
        let want = amount.min(stock);
        // "All" running out of stock is no surprise, unless there was none to begin with.
        if stock == 0 || (amount != u32::MAX && stock < amount) {
            trade.problem = Some(format!("{} has none left.", shop.keeper));
        }
        let purse = (0..self.layout.inventory).find_map(|s| {
            let stack = player.inventory.get(s).filter(|i| i.item == currency)?;
            Some((s, stack.count))
        });
        let (purse, money) = purse.unwrap_or((0, 0));
        let mut n = want.min(money / price);
        if n < want {
            trade.problem = Some(CANNOT_AFFORD.into());
        }
        // Paying may empty the purse and free its slot, so room is counted after paying. Buying fewer can only take
        // that slot back, so this settles within a few turns.
        let pay = |n: u32| {
            let mut after = player.inventory.clone();
            after.remove(purse, n * price);
            after
        };
        while n > 0 {
            let room = pay(n).room_for(item, stackable);
            if room >= n {
                break;
            }
            n = room;
            trade.problem = Some(FULL.into());
        }
        if n > 0 {
            let mut after = pay(n);
            if after.add(item, n, stackable) {
                player.inventory = after;
                shop.take(slot, n, self.tick);
                trade.changes.push((item, i64::from(n), "shop_buy"));
                trade
                    .changes
                    .push((currency, -i64::from(n * price), "shop_buy"));
            }
        }
        Some(trade)
    }

    /// Buy back up to `amount` of what is held for `id` in slot `slot`. `None` for a request that does not match it.
    fn buy_back(
        &mut self,
        id: PlayerId,
        shop: u32,
        slot: usize,
        item: u32,
        amount: u32,
    ) -> Option<Trade> {
        let currency = self.currency;
        let times = *self.buy_backs.get(&shop)?;
        let info = self.item_info.get(&item)?;
        let (price, stackable) = (buy_back_price(info.value, times), info.stackable);
        let player = self.players.get_mut(&id)?;
        let held = player.lost.get(slot).filter(|s| s.item == item)?.count;
        if amount == 0 {
            return None;
        }
        let mut trade = Trade::default();
        let want = amount.min(held);
        let purse = (0..self.layout.inventory).find_map(|s| {
            let stack = player.inventory.get(s).filter(|i| i.item == currency)?;
            Some((s, stack.count))
        });
        let (purse, money) = purse.unwrap_or((0, 0));
        let mut n = want.min(money / price);
        if n < want {
            trade.problem = Some(CANNOT_AFFORD.into());
        }
        let pay = |n: u32| {
            let mut after = player.inventory.clone();
            after.remove(purse, n * price);
            after
        };
        while n > 0 {
            let room = pay(n).room_for(item, stackable);
            if room >= n {
                break;
            }
            n = room;
            trade.problem = Some(FULL.into());
        }
        if n > 0 {
            let mut after = pay(n);
            if after.add(item, n, stackable) {
                player.inventory = after;
                player.lost[slot].count -= n;
                player.lost.retain(|s| s.count > 0);
                trade.changes.push((item, i64::from(n), "buy_back"));
                trade
                    .changes
                    .push((currency, -i64::from(n * price), "buy_back"));
            }
        }
        Some(trade)
    }

    /// Sell up to `amount` of what is in an inventory slot. `None` for a request that does not match what is carried.
    fn sell(
        &mut self,
        id: PlayerId,
        shop: u32,
        slot: usize,
        item: u32,
        amount: u32,
    ) -> Option<Trade> {
        let currency = self.currency;
        let player = self.players.get_mut(&id)?;
        let shop = self.shops.get_mut(&shop)?;
        player.inventory.get(slot).filter(|s| s.item == item)?;
        if amount == 0 {
            return None;
        }
        let refused = |problem: String| {
            Some(Trade {
                problem: Some(problem),
                ..Trade::default()
            })
        };
        let info = self.item_info.get(&item);
        let Some(info) = info.filter(|i| i.tradeable && item != currency) else {
            return refused(format!("{} won't buy that.", shop.keeper));
        };
        let price = sell_price(info.value);
        if price == 0 {
            return refused(format!("{} won't pay for that.", shop.keeper));
        }
        if !shop.takes(item) {
            return refused(format!("{} has no room for that.", shop.keeper));
        }
        let stock = shop.count_of(item);
        let slots = (slot..self.layout.inventory).chain(0..slot);
        let holding: Vec<(usize, u32)> = slots
            .filter_map(|s| {
                let stack = player.inventory.get(s).filter(|i| i.item == item)?;
                Some((s, stack.count))
            })
            .collect();
        let held: u32 = holding.iter().map(|&(_, count)| count).sum();
        let mut trade = Trade::default();
        let mut n = amount.min(held).min(MAX_STACK.saturating_sub(stock));
        let money: u32 = (0..self.layout.inventory)
            .filter_map(|s| player.inventory.get(s))
            .filter(|s| s.item == currency)
            .map(|s| s.count)
            .sum();
        let affordable = MAX_STACK.saturating_sub(money) / price;
        if affordable < n {
            n = affordable;
            trade.problem = Some(POCKETS_FULL.into());
        }
        if n == 0 {
            return Some(trade);
        }
        // Worked out on a copy, so that with nowhere to put the pay nothing changes at all.
        let mut after = player.inventory.clone();
        let mut left = n;
        for (s, _) in holding {
            left -= after.remove(s, left);
        }
        if !after.add(currency, n * price, true) {
            return refused(FULL.into());
        }
        player.inventory = after;
        shop.put(item, n, self.tick);
        trade.changes.push((item, -i64::from(n), "shop_sell"));
        trade
            .changes
            .push((currency, i64::from(n * price), "shop_sell"));
        Some(trade)
    }

    /// Restock and clear whatever is due.
    pub(super) fn stage_shops(&mut self) {
        let tick = self.tick;
        for shelf in self.shops.values_mut() {
            for item in shelf.drift(tick) {
                self.audit.push(AuditEntry {
                    tick,
                    character_id: None,
                    item,
                    count: -1,
                    reason: "shop_clear",
                });
            }
        }
    }

    /// Stage 8: tell each player whose shop opened, closed or changed.
    pub(super) fn stage_shop_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            let open = player.shop.and_then(|id| Some((id, self.shops.get(&id)?)));
            if let Some((id, _)) = open
                && self.buy_backs.contains_key(&id)
            {
                // A counter's shelf is its customer's own, so it changes with them and not with the shop.
                let items = held_shelf(&player.lost);
                let msg = if player.shop_told != Some(id) {
                    ServerMessage::ShopOpened {
                        shop: id,
                        items: items.clone(),
                    }
                } else if player.lost_told != items {
                    ServerMessage::Shop {
                        items: items.clone(),
                    }
                } else {
                    continue;
                };
                player.lost_told = items;
                player.shop_told = Some(id);
                out.push(Outbound {
                    conn: player.conn,
                    msg,
                });
                continue;
            }
            let msg = match (player.shop_told, open) {
                (told, Some((id, shop))) if told != Some(id) => ServerMessage::ShopOpened {
                    shop: id,
                    items: shop.items(),
                },
                (Some(_), Some((_, shop))) if shop.dirty => ServerMessage::Shop {
                    items: shop.items(),
                },
                (Some(_), None) => ServerMessage::ShopClosed,
                _ => continue,
            };
            player.shop_told = player.shop;
            out.push(Outbound {
                conn: player.conn,
                msg,
            });
        }
        for shop in self.shops.values_mut() {
            shop.dirty = false;
        }
    }

    /// What is on a shop's shelf.
    pub fn shelf(&self, shop: u32) -> Vec<SlotItem> {
        self.shops.get(&shop).map(Shelf::items).unwrap_or_default()
    }
}
