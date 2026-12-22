//! What is put away: the second, bigger container, shown where a script opens it (`open_bank`). Moving things in and
//! out is the engine's: everything stacks, there are no gaps, and each move saves the character at once with its audit
//! lines.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::inventory::{ItemStack, MAX_STACK, transfer};
use shared::protocol::{ClientMessage, ServerMessage};

const BANK_FULL: &str = "Your bank is full.";

impl World {
    /// The player has reached a bank.
    pub(super) fn open_bank(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.bank_open = true;
        }
    }

    /// One of the bank messages. All but closing are ignored unless the bank is open.
    pub(super) fn bank_intent(
        &mut self,
        id: PlayerId,
        msg: &ClientMessage,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if matches!(msg, ClientMessage::BankClose) {
            // The client has closed it already, so there is nothing to tell.
            player.bank_open = false;
            player.bank_told_open = false;
            return;
        }
        if !player.bank_open {
            return;
        }
        // What the bank does with a kind of thing.
        let (stacks_all, closes_gaps) = (self.layout.bank_stacks_all, self.layout.bank_closes_gaps);
        let kept_stacked =
            |item: u32| stacks_all || self.item_info.get(&item).is_some_and(|i| i.stackable);
        // `(item, change to what is carried or worn, reason)`.
        let mut changes: Vec<(u32, i64, &'static str)> = Vec::new();
        let mut problem = None;
        match *msg {
            ClientMessage::Deposit { slot, amount } => {
                let slot = usize::from(slot);
                if let Some(stack) = player.inventory.get(slot) {
                    let stacked = kept_stacked(stack.item);
                    let put = transfer(
                        &mut player.inventory,
                        slot,
                        amount,
                        &mut player.bank,
                        stacked,
                    );
                    if let Some(put) = put {
                        changes.push((put.item, -i64::from(put.count), "bank_deposit"));
                        problem = put.short.then_some(BANK_FULL);
                    }
                }
            }
            ClientMessage::DepositWorn { .. } | ClientMessage::DepositAll { .. } => {
                let (worn, only) = match *msg {
                    ClientMessage::DepositWorn { slot } => (true, Some(usize::from(slot))),
                    ClientMessage::DepositAll { worn } => (worn, None),
                    _ => return,
                };
                let from = if worn {
                    &mut player.worn
                } else {
                    &mut player.inventory
                };
                for slot in (0..from.size()).filter(|s| only.is_none_or(|o| o == *s)) {
                    let Some(stack) = from.get(slot) else {
                        continue;
                    };
                    // No more than this slot holds, so nothing else is taken along.
                    let stacked = kept_stacked(stack.item);
                    let put = transfer(from, slot, stack.count, &mut player.bank, stacked);
                    if let Some(put) = put {
                        changes.push((put.item, -i64::from(put.count), "bank_deposit"));
                        if put.short {
                            problem = Some(BANK_FULL);
                        }
                    }
                }
            }
            ClientMessage::Withdraw { slot, item, amount } => {
                let slot = usize::from(slot);
                let Some(stack) = player.bank.get(slot).filter(|s| s.item == item) else {
                    return;
                };
                let stackable = self.item_info.get(&item).is_some_and(|i| i.stackable);
                let want = amount.min(stack.count);
                let out = transfer(
                    &mut player.bank,
                    slot,
                    want,
                    &mut player.inventory,
                    stackable,
                );
                if let Some(out) = out {
                    problem = out.short.then_some(FULL);
                    if closes_gaps {
                        player.bank.compact();
                    }
                    changes.push((item, i64::from(out.count), "bank_withdraw"));
                }
            }
            ClientMessage::BankEquip { slot, item } => {
                let slot = usize::from(slot);
                if player.bank.get(slot).is_none_or(|s| s.item != item) {
                    return;
                }
                let Some(gear) = self.item_info.get(&item).and_then(|i| i.wear) else {
                    return;
                };
                // Worked out on a copy, so that with no room for what comes off nothing changes at all.
                let mut bank = player.bank.clone();
                // All the ammunition comes out together, as much as fits on the pile; of anything else, one.
                let piles = self.layout.piles(gear);
                let mut old = player.worn.get(gear);
                let same = old.filter(|o| piles && o.item == item);
                let already = same.map_or(0, |o| o.count);
                let taken = if piles {
                    let held = bank.get(slot).map_or(0, |s| s.count);
                    held.min(MAX_STACK - already)
                } else {
                    1
                };
                if taken == 0 {
                    return;
                }
                bank.remove(slot, taken);
                let count = already + taken;
                if same.is_some() {
                    old = None;
                }
                if let Some(old) = old
                    && !bank.add(old.item, old.count, true)
                {
                    problem = Some(BANK_FULL);
                } else {
                    if closes_gaps {
                        bank.compact();
                    }
                    player.bank = bank;
                    player.worn.take(gear);
                    player.worn.put(gear, ItemStack { item, count });
                    changes.push((item, i64::from(taken), "bank_withdraw"));
                    changes.push((item, -i64::from(taken), "equip"));
                    if let Some(old) = old {
                        changes.push((old.item, i64::from(old.count), "unequip"));
                        changes.push((old.item, -i64::from(old.count), "bank_deposit"));
                    }
                }
            }
            ClientMessage::BankMove { from, to, item } => {
                let from = usize::from(from);
                if player.bank.get(from).is_some_and(|s| s.item == item)
                    && player.bank.move_item(from, usize::from(to))
                    && closes_gaps
                {
                    player.bank.compact();
                }
                // Answered even when refused: the client has already shown the move.
                player.bank_dirty = true;
            }
            _ => {}
        }
        if let Some(text) = problem {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: text.into(),
                    speaker: None,
                },
            });
        }
        changes.retain(|&(_, count, _)| count != 0);
        self.banked(id, &changes);
    }

    /// Save `id` now, if anything went in or out.
    fn banked(&mut self, id: PlayerId, changes: &[(u32, i64, &'static str)]) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if changes.is_empty() {
            return;
        }
        player.bank_dirty = true;
        player.inventory_dirty = true;
        player.worn_dirty = true;
        let mut save = save_of(player);
        let (tick, character) = (self.tick, player.character_id);
        save.audit
            .extend(changes.iter().map(|&(item, count, reason)| AuditEntry {
                tick,
                character_id: Some(character),
                item,
                count,
                reason,
            }));
        self.saves.push(save);
    }

    /// Stage 8: tell each player whose bank opened, closed or changed.
    pub(super) fn stage_bank_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            let dirty = std::mem::take(&mut player.bank_dirty);
            let msg = match (player.bank_told_open, player.bank_open) {
                (false, true) => ServerMessage::BankOpened {
                    items: player.bank.items(),
                },
                (true, false) => ServerMessage::BankClosed,
                (true, true) if dirty => ServerMessage::Bank {
                    items: player.bank.items(),
                },
                _ => continue,
            };
            player.bank_told_open = player.bank_open;
            out.push(Outbound {
                conn: player.conn,
                msg,
            });
        }
    }

    /// What a player has in the bank.
    pub fn bank(&self, id: PlayerId) -> Vec<shared::inventory::SlotItem> {
        self.players
            .get(&id)
            .map(|p: &Player| p.bank.items())
            .unwrap_or_default()
    }
}
