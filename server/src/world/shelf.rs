//! Shelves: the container a shop keeps its goods in, shared by everyone who looks. Unlike a row of slots, a shop's own
//! line stays at none when sold out and drifts back; whatever else was sold to it is cleared away one at a time.
//! What is bought from and sold to a shelf changes goods and money together or not at all, and saves the character at
//! once with its audit lines.

use super::items::{FULL, tell};
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use crate::script::EngineEvent;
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

/// A buy or sell a player has asked for and that has been checked against what they see: what [`World::trade`] does.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ask {
    player: PlayerId,
    shop: u32,
    /// Of the shelf, the counter or the pack, as the player is buying or selling.
    slot: usize,
    item: u32,
    /// `u32::MAX` is all of them.
    amount: u32,
    selling: bool,
}

/// What a trade came to: the audit lines, and the word for what stopped it.
struct Trade {
    changes: Vec<(u32, i64, &'static str)>,
    word: &'static str,
}

/// Nothing traded, for this reason.
fn stopped(word: &'static str) -> Trade {
    Trade {
        changes: Vec::new(),
        word,
    }
}

impl World {
    /// Show `shop` to the player. False if there is no such shop.
    pub(super) fn open_shop(&mut self, id: PlayerId, shop: u32) -> bool {
        match self.players.get_mut(&id) {
            Some(player) if self.shops.contains_key(&shop) => {
                player.shop = Some(shop);
                true
            }
            _ => false,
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
        let (selling, slot, item, amount) = match *msg {
            ClientMessage::Buy { slot, item, amount } => (false, slot, item, amount),
            ClientMessage::Sell { slot, item, amount } => (true, slot, item, amount),
            _ => return,
        };
        let ask = Ask {
            player: id,
            shop,
            slot: usize::from(slot),
            item,
            amount,
            selling,
        };
        if self.raise_trade(ask, out) {
            return;
        }
        self.trade_by_rule(ask, out);
    }

    /// How many of what is asked for the shop or counter has, if the request matches what the player is looking at.
    /// A counter is offered nothing to check: it takes nothing, and says so to any offer.
    fn stock_asked(&self, ask: Ask) -> Option<u32> {
        let player = self.players.get(&ask.player)?;
        let shelf = self.shops.get(&ask.shop)?;
        let counter = self.buy_backs.contains_key(&ask.shop);
        if ask.selling {
            if counter {
                return Some(0);
            }
            player
                .inventory
                .get(ask.slot)
                .filter(|s| s.item == ask.item)?;
            return (ask.amount > 0).then(|| shelf.count_of(ask.item));
        }
        self.item_info.get(&ask.item)?;
        let stock = if counter {
            player
                .lost
                .get(ask.slot)
                .filter(|s| s.item == ask.item)?
                .count
        } else {
            shelf.at(ask.slot, ask.item)?
        };
        (ask.amount > 0).then_some(stock)
    }

    /// Hand a buy or sell to its handler and run it to the end. False if no script is bound.
    fn raise_trade(&mut self, ask: Ask, out: &mut Vec<Outbound>) -> bool {
        let Some(stock) = self.stock_asked(ask) else {
            return true;
        };
        let (Some(entity), Some(shelf), Some(scripts)) = (
            self.script_entity(ask.player.0),
            self.shops.get(&ask.shop),
            self.scripts.as_ref(),
        ) else {
            return false;
        };
        let info = self.item_info.get(&ask.item);
        let event = EngineEvent::Trade {
            actor: &entity,
            selling: ask.selling,
            shop: ask.shop,
            keeper: &shelf.keeper,
            item: ask.item,
            amount: (ask.amount != u32::MAX).then_some(ask.amount),
            value: info.map_or(0, |i| i.value),
            tradeable: info.is_some_and(|i| i.tradeable),
            stock,
            buy_back: self.buy_backs.get(&ask.shop).copied().unwrap_or(0),
        };
        let Some(script) = scripts.start_event(&event) else {
            return false;
        };
        let key = script.key().to_string();
        self.trading = Some(ask);
        self.run_to_end(ask.player.0, script, &key, out);
        self.trading = None;
        true
    }

    /// The `trade` verb: do what is being asked about at `price` each in `currency`, and save it with its audit lines.
    /// `None` when `id` has no request waiting.
    pub(super) fn trade(
        &mut self,
        id: PlayerId,
        price: u32,
        currency: u32,
    ) -> Option<&'static str> {
        let ask = self.trading.filter(|ask| ask.player == id)?;
        self.trading = None;
        // Money is not goods: trading it for itself would make more of it.
        let trade = if ask.item == currency {
            stopped("shelf")
        } else if ask.selling {
            self.sell(ask, price, currency)
        } else {
            self.buy(ask, price, currency)
        };
        let player = self.players.get_mut(&id)?;
        if !trade.changes.is_empty() {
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
        Some(trade.word)
    }

    /// The rules for a shop no script answers for.
    fn trade_by_rule(&mut self, ask: Ask, out: &mut Vec<Outbound>) {
        let Some(shelf) = self.shops.get(&ask.shop) else {
            return;
        };
        let keeper = shelf.keeper.clone();
        let currency = self.currency;
        let counter = self.buy_backs.get(&ask.shop).copied();
        let info = self.item_info.get(&ask.item);
        let value = info.map_or(0, |i| i.value);
        let tradeable = info.is_some_and(|i| i.tradeable);
        let price = match (counter, ask.selling) {
            (Some(_), true) => Err("They only sell things back here.".to_string()),
            (Some(times), false) => Ok(buy_back_price(value, times)),
            (None, false) => Ok(buy_price(value)),
            (None, true) if !tradeable || ask.item == currency => {
                Err(format!("{keeper} won't buy that."))
            }
            (None, true) if sell_price(value) == 0 => Err(format!("{keeper} won't pay for that.")),
            (None, true) => Ok(sell_price(value)),
        };
        let text = match price {
            Err(why) => Some(why),
            Ok(0) => None,
            Ok(price) => {
                self.trading = Some(ask);
                let word = self.trade(ask.player, price, currency);
                self.trading = None;
                match word {
                    Some("stock") if counter.is_none() => Some(format!("{keeper} has none left.")),
                    Some("money") => Some(CANNOT_AFFORD.into()),
                    Some("room") => Some(FULL.into()),
                    Some("purse") => Some(POCKETS_FULL.into()),
                    Some("shelf") => Some(format!("{keeper} has no room for that.")),
                    _ => None,
                }
            }
        };
        if let (Some(text), Some(player)) = (text, self.players.get(&ask.player)) {
            tell(player, text, out);
        }
    }

    /// Buy from the shelf, or back from what the counter holds.
    fn buy(&mut self, ask: Ask, price: u32, currency: u32) -> Trade {
        let Some(stock) = self.stock_asked(ask) else {
            return stopped("stock");
        };
        let counter = self.buy_backs.contains_key(&ask.shop);
        let stackable = self.item_info.get(&ask.item).is_some_and(|i| i.stackable);
        let (Some(player), Some(shelf)) = (
            self.players.get_mut(&ask.player),
            self.shops.get_mut(&ask.shop),
        ) else {
            return stopped("stock");
        };
        let want = ask.amount.min(stock);
        // "All" running out of stock is no surprise, unless there was none to begin with.
        let mut word = if stock == 0 || (ask.amount != u32::MAX && stock < ask.amount) {
            "stock"
        } else {
            "ok"
        };
        let purse = (0..self.layout.inventory).find_map(|s| {
            let stack = player.inventory.get(s).filter(|i| i.item == currency)?;
            Some((s, stack.count))
        });
        let (purse, money) = purse.unwrap_or((0, 0));
        let mut n = want.min(money / price);
        if n < want {
            word = "money";
        }
        // Paying may empty the purse and free its slot, so room is counted after paying. Buying fewer can only take
        // that slot back, so this settles within a few turns.
        let pay = |n: u32| {
            let mut after = player.inventory.clone();
            after.remove(purse, n * price);
            after
        };
        while n > 0 {
            let room = pay(n).room_for(ask.item, stackable);
            if room >= n {
                break;
            }
            n = room;
            word = "room";
        }
        let mut changes = Vec::new();
        if n > 0 {
            let mut after = pay(n);
            if after.add(ask.item, n, stackable) {
                player.inventory = after;
                let reason = if counter {
                    player.lost[ask.slot].count -= n;
                    player.lost.retain(|s| s.count > 0);
                    "buy_back"
                } else {
                    shelf.take(ask.slot, n, self.tick);
                    "shop_buy"
                };
                changes.push((ask.item, i64::from(n), reason));
                changes.push((currency, -i64::from(n * price), reason));
            }
        }
        Trade { changes, word }
    }

    /// Sell what is carried to the shelf.
    fn sell(&mut self, ask: Ask, price: u32, currency: u32) -> Trade {
        let counter = self.buy_backs.contains_key(&ask.shop);
        let (Some(player), Some(shelf)) = (
            self.players.get_mut(&ask.player),
            self.shops.get_mut(&ask.shop),
        ) else {
            return stopped("shelf");
        };
        let item = ask.item;
        if counter || !shelf.takes(item) {
            return stopped("shelf");
        }
        let stock = shelf.count_of(item);
        let slots = (ask.slot..self.layout.inventory).chain(0..ask.slot);
        let holding: Vec<(usize, u32)> = slots
            .filter_map(|s| {
                let stack = player.inventory.get(s).filter(|i| i.item == item)?;
                Some((s, stack.count))
            })
            .collect();
        let held: u32 = holding.iter().map(|&(_, count)| count).sum();
        let mut word = "ok";
        let mut n = ask.amount.min(held).min(MAX_STACK.saturating_sub(stock));
        let money: u32 = (0..self.layout.inventory)
            .filter_map(|s| player.inventory.get(s))
            .filter(|s| s.item == currency)
            .map(|s| s.count)
            .sum();
        let affordable = MAX_STACK.saturating_sub(money) / price;
        if affordable < n {
            n = affordable;
            word = "purse";
        }
        if n == 0 {
            return stopped(word);
        }
        // Worked out on a copy, so that with nowhere to put the pay nothing changes at all.
        let mut after = player.inventory.clone();
        let mut left = n;
        for (s, _) in holding {
            left -= after.remove(s, left);
        }
        if !after.add(currency, n * price, true) {
            return stopped("room");
        }
        player.inventory = after;
        shelf.put(item, n, self.tick);
        Trade {
            changes: vec![
                (item, -i64::from(n), "shop_sell"),
                (currency, i64::from(n * price), "shop_sell"),
            ],
            word,
        }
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
