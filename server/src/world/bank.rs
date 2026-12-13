//! The bank: a second, bigger container only reachable at a booth or lockbox. Everything stacks in it and it has no
//! gaps. Every deposit and withdrawal saves the character at once with its audit lines.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::equipment::GearSlot;
use shared::inventory::{Container, INVENTORY_SLOTS, ItemStack, MAX_STACK};
use shared::protocol::{ClientMessage, ServerMessage};

const BANK_FULL: &str = "Your bank is full.";
const NO_SCRIP: &str = "Scrip stays in your pocket.";
const CARGO_FULL: &str = "The cargo bed is full.";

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
            player.bank_is_cargo = false;
        }
    }

    /// The player has opened the cargo bed.
    pub(super) fn open_cargo(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.bank_open = true;
            player.bank_is_cargo = true;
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
        let cargo = player.bank_is_cargo;
        // The cargo bed takes things from the inventory and gives them back, and has no part in what is worn.
        if cargo
            && matches!(
                msg,
                ClientMessage::DepositWorn { .. }
                    | ClientMessage::DepositAll { worn: true }
                    | ClientMessage::BankEquip { .. }
            )
        {
            return;
        }
        let (full_text, deposit_reason, withdraw_reason) = if cargo {
            (CARGO_FULL, "cargo_deposit", "cargo_withdraw")
        } else {
            (BANK_FULL, "bank_deposit", "bank_withdraw")
        };
        let gear = GearSlot::ALL.len();
        // `(item, change to what is carried or worn, reason)`.
        let mut changes: Vec<(u32, i64, &'static str)> = Vec::new();
        let mut problem = None;
        match *msg {
            ClientMessage::Deposit { slot, amount } => {
                let store = if cargo {
                    &mut player.cargo
                } else {
                    &mut player.bank
                };
                // Scrip is carried, not hauled.
                let barred = cargo
                    && player
                        .inventory
                        .get(usize::from(slot))
                        .is_some_and(|s| s.item == self.currency);
                let put = if barred {
                    problem = Some(NO_SCRIP);
                    None
                } else {
                    put_away(
                        &mut player.inventory,
                        INVENTORY_SLOTS,
                        usize::from(slot),
                        amount,
                        store,
                    )
                };
                if let Some((item, moved, full)) = put {
                    changes.push((item, -i64::from(moved), deposit_reason));
                    problem = full.then_some(full_text);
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
                    if cargo && stack.item == self.currency {
                        problem = Some(NO_SCRIP);
                        continue;
                    }
                    let store = if cargo {
                        &mut player.cargo
                    } else {
                        &mut player.bank
                    };
                    let put = put_away(from, size, slot, stack.count, store);
                    if let Some((item, moved, full)) = put {
                        changes.push((item, -i64::from(moved), deposit_reason));
                        if full {
                            problem = Some(full_text);
                        }
                    }
                }
            }
            ClientMessage::Withdraw { slot, item, amount } => {
                let slot = usize::from(slot);
                let store = if cargo {
                    &mut player.cargo
                } else {
                    &mut player.bank
                };
                let Some(stack) = store.get(slot).filter(|s| s.item == item) else {
                    return;
                };
                let stackable = self.item_info.get(&item).is_some_and(|i| i.stackable);
                let want = amount.min(stack.count);
                let fits = want.min(player.inventory.room_for(item, stackable));
                problem = (fits < want).then_some(FULL);
                if fits > 0 && player.inventory.add(item, fits, stackable) {
                    store.remove(slot, fits);
                    store.compact();
                    changes.push((item, i64::from(fits), withdraw_reason));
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
                let stackable = self.item_info.get(&item).is_some_and(|i| i.stackable);
                let mut old = player.worn.get(gear.index());
                let same = old.filter(|o| stackable && o.item == item);
                let already = same.map_or(0, |o| o.count);
                let taken = if stackable {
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
                    bank.compact();
                    player.bank = bank;
                    player.worn.take(gear.index());
                    player.worn.put(gear.index(), ItemStack { item, count });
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
                let store = if cargo {
                    &mut player.cargo
                } else {
                    &mut player.bank
                };
                if store.get(from).is_some_and(|s| s.item == item)
                    && store.move_item(from, usize::from(to))
                {
                    store.compact();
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
                (false, true) if player.bank_is_cargo => ServerMessage::CargoOpened {
                    items: player.cargo.items(),
                },
                (false, true) => ServerMessage::BankOpened {
                    items: player.bank.items(),
                },
                (true, false) => ServerMessage::BankClosed,
                (true, true) if dirty => ServerMessage::Bank {
                    items: if player.bank_is_cargo {
                        player.cargo.items()
                    } else {
                        player.bank.items()
                    },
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

    /// What a player has on the cargo bed.
    pub fn cargo(&self, id: PlayerId) -> Vec<shared::inventory::SlotItem> {
        self.players
            .get(&id)
            .map(|p: &Player| p.cargo.items())
            .unwrap_or_default()
    }
}
