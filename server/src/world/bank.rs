//! The bank: a second, bigger container only reachable at a booth or lockbox. Everything stacks in it and it has no
//! gaps. Every deposit and withdrawal saves the character at once with its audit lines.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::equipment::GearSlot;
use shared::inventory::{Container, INVENTORY_SLOTS};
use shared::protocol::{ClientMessage, ServerMessage};

const BANK_FULL: &str = "Your bank is full.";

/// Move up to `amount` of the item in slot `first` of `from` into the bank, going on to the other slots holding it.
/// Returns the item, how many moved, and whether the bank had no room for the rest.
fn put_away(
    from: &mut Container,
    size: usize,
    first: usize,
    amount: u32,
    bank: &mut Container,
) -> Option<(u32, u32, bool)> {
    let item = from.get(first)?.item;
    let (mut moved, mut full) = (0, false);
    for slot in (first..size).chain(0..first) {
        let Some(stack) = from.get(slot).filter(|s| s.item == item) else {
            continue;
        };
        let want = stack.count.min(amount - moved);
        let fits = want.min(bank.room_for(item, true));
        full |= fits < want;
        if fits == 0 {
            break;
        }
        from.remove(slot, fits);
        bank.add(item, fits, true);
        moved += fits;
    }
    Some((item, moved, full))
}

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
        let gear = GearSlot::ALL.len();
        // `(item, change to what is carried or worn)`.
        let mut changes: Vec<(u32, i64)> = Vec::new();
        let mut problem = None;
        match *msg {
            ClientMessage::Deposit { slot, amount } => {
                let put = put_away(
                    &mut player.inventory,
                    INVENTORY_SLOTS,
                    usize::from(slot),
                    amount,
                    &mut player.bank,
                );
                if let Some((item, moved, full)) = put {
                    changes.push((item, -i64::from(moved)));
                    problem = full.then_some(BANK_FULL);
                }
            }
            ClientMessage::DepositWorn { .. } | ClientMessage::DepositAll { .. } => {
                let (worn, only) = match *msg {
                    ClientMessage::DepositWorn { slot } => (true, Some(usize::from(slot))),
                    ClientMessage::DepositAll { worn } => (worn, None),
                    _ => return,
                };
                let (from, size) = if worn {
                    (&mut player.worn, gear)
                } else {
                    (&mut player.inventory, INVENTORY_SLOTS)
                };
                for slot in (0..size).filter(|s| only.is_none_or(|o| o == *s)) {
                    let Some(stack) = from.get(slot) else {
                        continue;
                    };
                    // No more than this slot holds, so nothing else is taken along.
                    let put = put_away(from, size, slot, stack.count, &mut player.bank);
                    if let Some((item, moved, full)) = put {
                        changes.push((item, -i64::from(moved)));
                        if full {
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
                let fits = want.min(player.inventory.room_for(item, stackable));
                problem = (fits < want).then_some(FULL);
                if fits > 0 && player.inventory.add(item, fits, stackable) {
                    player.bank.remove(slot, fits);
                    player.bank.compact();
                    changes.push((item, i64::from(fits)));
                }
            }
            ClientMessage::BankMove { from, to, item } => {
                let from = usize::from(from);
                if player.bank.get(from).is_some_and(|s| s.item == item)
                    && player.bank.move_item(from, usize::from(to))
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
        changes.retain(|&(_, count)| count != 0);
        self.banked(id, &changes);
    }

    /// Save `id` now, if anything went in or out.
    fn banked(&mut self, id: PlayerId, changes: &[(u32, i64)]) {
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
            .extend(changes.iter().map(|&(item, count)| AuditEntry {
                tick,
                character_id: Some(character),
                item,
                count,
                reason: if count < 0 {
                    "bank_deposit"
                } else {
                    "bank_withdraw"
                },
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
