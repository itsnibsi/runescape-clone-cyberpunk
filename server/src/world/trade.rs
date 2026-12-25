//! Trading between two players: a request, an offer screen, a last look, and one swap (`docs/design/economy.md`).
//!
//! Offered things never leave their owner's inventory: an offer only names slots and counts, so a crash, a disconnect
//! or a cancel has nothing to give back. Whatever else changes a pack (dropping, eating, wearing, a script) shrinks the
//! offer to what is still there and clears both acceptances. The swap happens inside one tick, on copies of both packs
//! that replace the real ones only if everything fits, and the two saves it makes are written in one transaction
//! (`SaveRequest::with`).

use super::items::tell;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::chat::CHAT_GAP_TICKS;
use shared::constants::TICKS_PER_BEAT;
use shared::inventory::{Container, ItemStack, SlotItem};
use shared::protocol::{ServerMessage, TradeStage};
use shared::social::INVITE_TICKS;
use std::collections::{BTreeMap, BTreeSet};

/// How far apart, in tiles, two people can ask and stay trading (same plane).
pub const TRADE_REACH: i32 = 5;
/// So long after their last blow, given or taken, someone is still fighting.
const QUIET_TICKS: u64 = 6 * TICKS_PER_BEAT;

const NO_TARGET: &str = "You can't trade with that.";
const NOT_TRADEABLE: &str = "That can't be traded.";

#[derive(Debug, Default)]
pub(super) struct Trades {
    /// Who was asked, by whom, and the tick it lapses.
    requests: BTreeMap<PlayerId, (PlayerId, u64)>,
    /// By trade number.
    open: BTreeMap<u32, Trade>,
    of: BTreeMap<PlayerId, u32>,
    next: u32,
    /// Numbers the screens, across all trades, so that an old acceptance fits no new one.
    revision: u32,
}

#[derive(Debug)]
struct Trade {
    sides: [Side; 2],
    stage: TradeStage,
    revision: u32,
    /// Someone has accepted at least once: from then on a change is marked.
    seen_accept: bool,
    /// Both are to be shown it again.
    dirty: bool,
}

#[derive(Debug)]
struct Side {
    id: PlayerId,
    /// By the owner's inventory slot.
    offer: BTreeMap<u8, ItemStack>,
    accepted: bool,
    /// Slots of this offer that changed after an acceptance and that the other has not accepted since.
    marked: BTreeSet<u8>,
}

impl Side {
    fn new(id: PlayerId) -> Self {
        Self {
            id,
            offer: BTreeMap::new(),
            accepted: false,
            marked: BTreeSet::new(),
        }
    }

    fn items(&self) -> Vec<SlotItem> {
        self.offer
            .iter()
            .map(|(&slot, stack)| SlotItem {
                slot,
                item: stack.item,
                count: stack.count,
            })
            .collect()
    }
}

impl Trade {
    fn side(&self, id: PlayerId) -> usize {
        usize::from(self.sides[1].id == id)
    }

    /// Something offered is not what it was: nobody has accepted this.
    fn changed(&mut self, revision: u32, side: usize, slots: &[u8]) {
        if self.seen_accept {
            self.sides[side].marked.extend(slots);
        }
        self.restart(revision);
    }

    /// Back to the offer screen with nothing accepted.
    fn restart(&mut self, revision: u32) {
        for side in &mut self.sides {
            side.accepted = false;
        }
        self.stage = TradeStage::Offer;
        self.revision = revision;
        self.dirty = true;
    }
}

/// Why two people cannot trade, or cannot go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unfit {
    Far,
    Fighting,
    Down,
    Riding,
    Banking,
}

impl Unfit {
    fn ends_it(self) -> &'static str {
        match self {
            Unfit::Far => "The trade is off: you are too far apart.",
            Unfit::Fighting => "The trade is off: there is a fight.",
            Unfit::Down => "The trade is off: somebody is down.",
            Unfit::Riding => "The trade is off: somebody has ridden away.",
            Unfit::Banking => "The trade is off: somebody is busy elsewhere.",
        }
    }
}

/// How the two packs come out of a swap, and what stopped it if it cannot be made.
fn swapped(
    packs: [&Container; 2],
    offers: [&BTreeMap<u8, ItemStack>; 2],
    stackable: impl Fn(u32) -> bool,
) -> Result<[Container; 2], usize> {
    let mut after = [packs[0].clone(), packs[1].clone()];
    // Everything leaves first, so that what is given makes room for what comes.
    for side in 0..2 {
        for (&slot, stack) in offers[side] {
            let slot = usize::from(slot);
            if after[side].get(slot).is_none_or(|s| s.item != stack.item)
                || after[side].remove(slot, stack.count) != stack.count
            {
                return Err(side);
            }
        }
    }
    for side in 0..2 {
        for stack in offers[1 - side].values() {
            if !after[side].add(stack.item, stack.count, stackable(stack.item)) {
                return Err(side);
            }
        }
    }
    Ok(after)
}

/// What an offer comes to, by item.
fn sums(offer: &BTreeMap<u8, ItemStack>) -> BTreeMap<u32, i64> {
    let mut sums = BTreeMap::new();
    for stack in offer.values() {
        *sums.entry(stack.item).or_insert(0) += i64::from(stack.count);
    }
    sums
}

impl World {
    fn say_to(&self, id: PlayerId, text: impl Into<String>, out: &mut Vec<Outbound>) {
        if let Some(player) = self.players.get(&id) {
            tell(player, text, out);
        }
    }

    /// Those whom a creature is after.
    pub(super) fn hunted(&self) -> BTreeSet<u32> {
        self.npcs
            .values()
            .filter_map(|n| n.creature.target)
            .collect()
    }

    /// Fighting, or so lately that it still counts, or being hunted.
    fn fighting(&self, player: &Player, hunted: &BTreeSet<u32>) -> bool {
        player.creature.target.is_some() || self.under_attack(player, hunted)
    }

    /// Hunted, or in a fight a moment ago, whatever they are after themself.
    pub(super) fn under_attack(&self, player: &Player, hunted: &BTreeSet<u32>) -> bool {
        hunted.contains(&player.id.0)
            || player.creature.last_fight > self.tick.saturating_sub(QUIET_TICKS)
    }

    pub(super) fn in_a_fight(&self, player: &Player) -> bool {
        self.fighting(player, &self.hunted())
    }

    /// Whether `player` is on their feet, at peace, off the trams and not trading: fit for the Exchange.
    pub(super) fn fit_for_business(&self, player: &Player) -> bool {
        player.creature.health > 0
            && !player.riding
            && !self.fighting(player, &self.hunted())
            && !self.trades.of.contains_key(&player.id)
    }

    fn unfit(&self, player: &Player, hunted: &BTreeSet<u32>) -> Option<Unfit> {
        if player.creature.health == 0 {
            Some(Unfit::Down)
        } else if player.riding {
            Some(Unfit::Riding)
        } else if self.fighting(player, hunted) {
            Some(Unfit::Fighting)
        } else if player.bank_open || player.shop.is_some() || player.exchange_open {
            Some(Unfit::Banking)
        } else {
            None
        }
    }

    /// Why `a` and `b` cannot trade just now, and which of them it is about.
    fn unfit_pair(
        &self,
        a: PlayerId,
        b: PlayerId,
        hunted: &BTreeSet<u32>,
    ) -> Option<(Unfit, PlayerId)> {
        let (Some(one), Some(two)) = (self.players.get(&a), self.players.get(&b)) else {
            return Some((Unfit::Far, b));
        };
        for player in [one, two] {
            if let Some(why) = self.unfit(player, hunted) {
                return Some((why, player.id));
            }
        }
        let apart = (one.pos.x.abs_diff(two.pos.x)).max(one.pos.y.abs_diff(two.pos.y));
        let near = one.pos.plane == two.pos.plane && apart <= TRADE_REACH.unsigned_abs();
        (!near).then_some((Unfit::Far, b))
    }

    /// Tell `id` why `other` cannot be traded with, if they cannot.
    fn refuses(&self, id: PlayerId, other: PlayerId, out: &mut Vec<Outbound>) -> bool {
        let Some((why, about)) = self.unfit_pair(id, other, &self.hunted()) else {
            return false;
        };
        let text = match why {
            Unfit::Far => "Get closer to them.",
            _ if about == id => "You can't trade right now.",
            Unfit::Banking => "They are busy.",
            _ => "They can't trade right now.",
        };
        self.say_to(id, text, out);
        true
    }

    /// `TradeRequest`: ask the player with entity id `entity`, or answer them.
    pub(super) fn trade_request(&mut self, id: PlayerId, entity: u32, out: &mut Vec<Outbound>) {
        let other = PlayerId(entity);
        if other == id {
            return self.say_to(id, "You would only be trading with yourself.", out);
        }
        let Some(their_name) = self.players.get(&other).map(|p| p.name.clone()) else {
            return self.say_to(id, NO_TARGET, out);
        };
        if let Some(&number) = self.trades.of.get(&id) {
            let trade = &self.trades.open[&number];
            if trade.sides[1 - trade.side(id)].id != other {
                self.say_to(id, "Finish this trade first.", out);
            }
            return;
        }
        let asked_me = (self.trades.requests.get(&id))
            .is_some_and(|&(by, until)| by == other && self.tick < until);
        if asked_me {
            return self.trade_answer(id, out);
        }
        let Some(me) = self.players.get_mut(&id) else {
            return;
        };
        // One pace with everything typed, as for invitations.
        if self.tick < me.chat_ready {
            return self.say_to(id, super::chat::SLOW_DOWN, out);
        }
        me.chat_ready = self.tick + CHAT_GAP_TICKS;
        let my_name = me.name.clone();
        if self.trades.of.contains_key(&other) {
            return self.say_to(id, "They are busy.", out);
        }
        if self.refuses(id, other, out) {
            return;
        }
        let pending = self.trades.requests.get(&other);
        if pending.is_some_and(|&(_, until)| self.tick < until) {
            return self.say_to(id, "They are thinking about a request already.", out);
        }
        self.say_to(id, format!("You ask {their_name} to trade."), out);
        // Somebody ignored is not told.
        if (self.players.get(&other)).is_some_and(|p| World::is_ignoring(p, &my_name)) {
            return;
        }
        self.trades
            .requests
            .insert(other, (id, self.tick + INVITE_TICKS));
        let text = format!(
            "{my_name} wishes to trade with you: /accept or /decline, or choose Trade with them."
        );
        self.say_to(other, text, out);
    }

    /// Whether somebody has asked `id` to trade and is still waiting.
    pub(super) fn trade_asked(&self, id: PlayerId) -> bool {
        (self.trades.requests.get(&id)).is_some_and(|&(_, until)| self.tick < until)
    }

    /// Take up the request made to `id`.
    pub(super) fn trade_answer(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let request = self.trades.requests.remove(&id);
        let Some((by, _)) = request.filter(|&(_, until)| self.tick < until) else {
            return self.say_to(id, "Nobody has asked you to trade.", out);
        };
        // Things may have changed since they asked.
        if !self.players.contains_key(&by) {
            return self.say_to(id, "They have gone.", out);
        }
        if self.trades.of.contains_key(&id) {
            return self.say_to(id, "Finish this trade first.", out);
        }
        if self.trades.of.contains_key(&by) {
            return self.say_to(id, "They are busy.", out);
        }
        if self.refuses(id, by, out) {
            return;
        }
        let number = self.trades.next;
        self.trades.next = number.wrapping_add(1);
        self.trades.revision = self.trades.revision.wrapping_add(1);
        let revision = self.trades.revision;
        self.trades.open.insert(
            number,
            Trade {
                sides: [Side::new(by), Side::new(id)],
                stage: TradeStage::Offer,
                revision,
                seen_accept: false,
                dirty: true,
            },
        );
        for who in [by, id] {
            self.trades.of.insert(who, number);
        }
        // Nobody else is left waiting on either of them.
        self.trades
            .requests
            .retain(|to, (from, _)| ![id, by].contains(to) && ![id, by].contains(from));
    }

    /// Turn down a request, or call off the trade: `TradeDecline` and `/decline`. `false` if there was neither.
    pub(super) fn trade_decline(&mut self, id: PlayerId, out: &mut Vec<Outbound>) -> bool {
        if let Some(&number) = self.trades.of.get(&id) {
            let name = self
                .players
                .get(&id)
                .map_or_else(String::new, |p| p.name.clone());
            let other = self.close_trade(number, false, out);
            self.say_to(id, "You call off the trade.", out);
            for who in other.into_iter().flatten().filter(|&w| w != id) {
                self.say_to(who, format!("{name} calls off the trade."), out);
            }
            return true;
        }
        let Some((by, until)) = self.trades.requests.remove(&id) else {
            return false;
        };
        if self.tick >= until {
            return false;
        }
        let name = self
            .players
            .get(&id)
            .map_or_else(String::new, |p| p.name.clone());
        self.say_to(by, format!("{name} would rather not."), out);
        self.say_to(id, "You decline.", out);
        true
    }

    /// Forget trade `number` and shut both windows. Returns who was in it.
    fn close_trade(
        &mut self,
        number: u32,
        done: bool,
        out: &mut Vec<Outbound>,
    ) -> Option<[PlayerId; 2]> {
        let trade = self.trades.open.remove(&number)?;
        let both = [trade.sides[0].id, trade.sides[1].id];
        for who in both {
            self.trades.of.remove(&who);
            if let Some(player) = self.players.get(&who) {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::TradeClosed { done },
                });
            }
        }
        Some(both)
    }

    fn end_trade(&mut self, number: u32, why: &str, out: &mut Vec<Outbound>) {
        for who in self.close_trade(number, false, out).into_iter().flatten() {
            self.say_to(who, why, out);
        }
    }

    /// `id` has left the world, or been knocked out.
    pub(super) fn trade_gone(&mut self, id: PlayerId, why: &str, out: &mut Vec<Outbound>) {
        self.trades
            .requests
            .retain(|&to, &mut (from, _)| to != id && from != id);
        if let Some(&number) = self.trades.of.get(&id) {
            self.end_trade(number, why, out);
        }
    }

    /// Two inventory slots of `id` changed places: what is offered goes with its things.
    pub(super) fn trade_slots_moved(&mut self, id: PlayerId, from: u8, to: u8) {
        let Some(number) = self.trades.of.get(&id) else {
            return;
        };
        let Some(trade) = self.trades.open.get_mut(number) else {
            return;
        };
        let side = &mut trade.sides[usize::from(trade.sides[1].id == id)];
        let (a, b) = (side.offer.remove(&from), side.offer.remove(&to));
        side.offer.extend(a.map(|s| (to, s)));
        side.offer.extend(b.map(|s| (from, s)));
        let (a, b) = (side.marked.remove(&from), side.marked.remove(&to));
        side.marked.extend(a.then_some(to));
        side.marked.extend(b.then_some(from));
        trade.dirty = true;
    }

    /// Shrink both offers to what is still there to give.
    fn refresh_trade(&mut self, number: u32) {
        let Some(trade) = self.trades.open.get_mut(&number) else {
            return;
        };
        for side in 0..2 {
            let Some(player) = self.players.get(&trade.sides[side].id) else {
                continue;
            };
            let mut lost = Vec::new();
            trade.sides[side].offer.retain(|&slot, offered| {
                let held = (player.inventory.get(usize::from(slot))).filter(|s| {
                    s.item == offered.item
                        && self.item_info.get(&s.item).is_some_and(|i| i.tradeable)
                });
                let count = held.map_or(0, |s| s.count.min(offered.count));
                if count != offered.count {
                    lost.push(slot);
                    offered.count = count;
                }
                count > 0
            });
            if !lost.is_empty() {
                self.trades.revision = self.trades.revision.wrapping_add(1);
                trade.changed(self.trades.revision, side, &lost);
            }
        }
    }

    /// `TradeOffer`, or with `back` `TradeWithdraw`: move up to `amount` of `item` into or out of the offer, from slot
    /// `first` and then the others that hold it.
    pub(super) fn trade_move(
        &mut self,
        id: PlayerId,
        (first, item, amount): (u8, u32, u32),
        back: bool,
        out: &mut Vec<Outbound>,
    ) {
        let Some(&number) = self.trades.of.get(&id) else {
            return;
        };
        self.refresh_trade(number);
        let (Some(trade), Some(player)) =
            (self.trades.open.get_mut(&number), self.players.get(&id))
        else {
            return;
        };
        // The last look is for looking.
        if trade.stage != TradeStage::Offer {
            return;
        }
        let holds = |slot: u8| {
            let held = player.inventory.get(usize::from(slot));
            held.filter(|s| s.item == item)
        };
        let side = trade.side(id);
        let offer = &mut trade.sides[side].offer;
        // The client names what it saw in the first slot; a wrong guess moves nothing.
        let there = if back {
            offer.get(&first).is_some_and(|s| s.item == item)
        } else {
            holds(first).is_some()
        };
        if !there {
            return;
        }
        if !back && !self.item_info.get(&item).is_some_and(|i| i.tradeable) {
            return tell(player, NOT_TRADEABLE, out);
        }
        let size = u8::try_from(player.inventory.size()).unwrap_or(u8::MAX);
        let mut left = amount;
        let mut touched = Vec::new();
        for slot in (first..size).chain(0..first) {
            let offered = offer.get(&slot).filter(|s| s.item == item);
            let offered = offered.map_or(0, |s| s.count);
            let there = if back {
                offered
            } else {
                holds(slot).map_or(0, |s| s.count.saturating_sub(offered))
            };
            let n = there.min(left);
            if n == 0 {
                continue;
            }
            left -= n;
            touched.push(slot);
            let count = if back { offered - n } else { offered + n };
            if count == 0 {
                offer.remove(&slot);
            } else {
                offer.insert(slot, ItemStack { item, count });
            }
        }
        if !touched.is_empty() {
            self.trades.revision = self.trades.revision.wrapping_add(1);
            trade.changed(self.trades.revision, side, &touched);
        }
    }

    /// `TradeAccept`: `id` accepts the screen numbered `revision`.
    pub(super) fn trade_accept(&mut self, id: PlayerId, revision: u32, out: &mut Vec<Outbound>) {
        let Some(&number) = self.trades.of.get(&id) else {
            return;
        };
        let Some(trade) = self.trades.open.get(&number) else {
            return;
        };
        let (a, b) = (trade.sides[0].id, trade.sides[1].id);
        // The other may have walked off, or a fight begun, earlier in this very tick.
        if let Some((why, _)) = self.unfit_pair(a, b, &self.hunted()) {
            return self.end_trade(number, why.ends_it(), out);
        }
        self.refresh_trade(number);
        let Some(trade) = self.trades.open.get(&number) else {
            return;
        };
        if trade.revision != revision {
            return;
        }
        let side = trade.side(id);
        let other = trade.sides[1 - side].id;
        let after = match self.trade_fits(trade) {
            Ok(after) => after,
            Err(short) => {
                let (mine, theirs) = if short == side {
                    (id, other)
                } else {
                    (other, id)
                };
                self.say_to(mine, "You have no room for that.", out);
                self.say_to(theirs, "They have no room for that.", out);
                self.trades.revision = self.trades.revision.wrapping_add(1);
                if let Some(trade) = self.trades.open.get_mut(&number) {
                    trade.restart(self.trades.revision);
                }
                return;
            }
        };
        let Some(trade) = self.trades.open.get_mut(&number) else {
            return;
        };
        trade.sides[side].accepted = true;
        // What the other changed has now been seen.
        trade.sides[1 - side].marked.clear();
        trade.seen_accept = true;
        trade.dirty = true;
        if !trade.sides[1 - side].accepted {
            return;
        }
        if trade.stage == TradeStage::Offer {
            self.trades.revision = self.trades.revision.wrapping_add(1);
            trade.restart(self.trades.revision);
            trade.stage = TradeStage::Confirm;
        } else {
            self.swap(number, after, out);
        }
    }

    /// Both packs as the swap would leave them, or the side with no room.
    fn trade_fits(&self, trade: &Trade) -> Result<[Container; 2], usize> {
        let [a, b] = &trade.sides;
        let (Some(one), Some(two)) = (self.players.get(&a.id), self.players.get(&b.id)) else {
            return Err(0);
        };
        swapped(
            [&one.inventory, &two.inventory],
            [&a.offer, &b.offer],
            |item| self.item_info.get(&item).is_some_and(|i| i.stackable),
        )
    }

    /// Both have had the last look: the packs change, both are logged, and both are saved together.
    fn swap(&mut self, number: u32, after: [Container; 2], out: &mut Vec<Outbound>) {
        let Some(trade) = self.trades.open.get(&number) else {
            return;
        };
        let ids = [trade.sides[0].id, trade.sides[1].id];
        let gave = [sums(&trade.sides[0].offer), sums(&trade.sides[1].offer)];
        let characters = ids.map(|id| self.players.get(&id).map(|p| p.character_id));
        let [Some(a), Some(b)] = characters else {
            return;
        };
        let characters = [a, b];
        let tick = self.tick;
        let mut saves = Vec::new();
        for (side, pack) in after.into_iter().enumerate() {
            let Some(player) = self.players.get_mut(&ids[side]) else {
                return;
            };
            player.inventory = pack;
            player.inventory_dirty = true;
            let line = |item: u32, count: i64, reason: &'static str| AuditEntry {
                tick,
                character_id: Some(characters[side]),
                item,
                count,
                reason,
            };
            let mut save = save_of(player);
            save.with = Some(characters[1 - side]);
            save.audit = (gave[side].iter())
                .map(|(&item, &n)| line(item, -n, "trade_give"))
                .chain((gave[1 - side].iter()).map(|(&item, &n)| line(item, n, "trade_receive")))
                .collect();
            saves.push(save);
        }
        self.saves.extend(saves);
        for who in self.close_trade(number, true, out).into_iter().flatten() {
            self.say_to(who, "The trade is done.", out);
        }
    }

    /// Lapsed requests go, broken trades end, and offers are kept to what is still there.
    pub(super) fn stage_trades(&mut self, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        self.trades
            .requests
            .retain(|_, &mut (_, until)| tick < until);
        if self.trades.open.is_empty() {
            return;
        }
        let hunted = self.hunted();
        let open: Vec<(u32, PlayerId, PlayerId)> = (self.trades.open.iter())
            .map(|(&n, t)| (n, t.sides[0].id, t.sides[1].id))
            .collect();
        for (number, a, b) in open {
            if let Some((why, _)) = self.unfit_pair(a, b, &hunted) {
                self.end_trade(number, why.ends_it(), out);
            } else {
                self.refresh_trade(number);
            }
        }
    }

    /// Stage 8: show both of a trade that changed.
    pub(super) fn stage_trade_views(&mut self, out: &mut Vec<Outbound>) {
        for trade in self.trades.open.values_mut() {
            if !std::mem::take(&mut trade.dirty) {
                continue;
            }
            for side in 0..2 {
                let (mine, theirs) = (&trade.sides[side], &trade.sides[1 - side]);
                let (Some(me), Some(them)) =
                    (self.players.get(&mine.id), self.players.get(&theirs.id))
                else {
                    continue;
                };
                out.push(Outbound {
                    conn: me.conn,
                    msg: ServerMessage::Trade {
                        with: them.name.clone(),
                        revision: trade.revision,
                        stage: trade.stage,
                        mine: mine.items(),
                        theirs: theirs.items(),
                        marked: theirs.marked.iter().copied().collect(),
                        accepted: mine.accepted,
                        they_accepted: theirs.accepted,
                    },
                });
            }
        }
    }

    pub(super) fn trade_digest(&self) -> Vec<u64> {
        let t = &self.trades;
        // Nothing while nobody has ever traded, so that a world without it is digested as before.
        if t.next == 0 && t.requests.is_empty() {
            return Vec::new();
        }
        let mut words = vec![u64::from(t.next), u64::from(t.revision)];
        for (to, &(from, until)) in &t.requests {
            words.extend([u64::from(to.0), u64::from(from.0), until]);
        }
        words.push(t.open.len() as u64);
        for (&number, trade) in &t.open {
            words.extend([
                u64::from(number),
                u64::from(trade.stage == TradeStage::Confirm),
                u64::from(trade.revision),
                u64::from(trade.seen_accept),
            ]);
            for side in &trade.sides {
                words.extend([u64::from(side.id.0), u64::from(side.accepted)]);
                words.push(side.offer.len() as u64);
                for (&slot, stack) in &side.offer {
                    let (item, count) = (u64::from(stack.item), u64::from(stack.count));
                    words.extend([u64::from(slot), item, count]);
                }
                words.push(side.marked.len() as u64);
                words.extend(side.marked.iter().map(|&s| u64::from(s)));
            }
        }
        words
    }
}

#[cfg(test)]
impl World {
    /// The screen number and stage of the one trade open.
    pub(super) fn trade_revision(&self) -> Option<u32> {
        self.trades.open.values().next().map(|t| t.revision)
    }

    pub(super) fn trade_stage(&self) -> Option<TradeStage> {
        self.trades.open.values().next().map(|t| t.stage)
    }
}
