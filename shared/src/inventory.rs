//! A fixed row of slots holding items: the inventory, what is worn and the bank; shops later.

use serde::{Deserialize, Serialize};

pub const INVENTORY_SLOTS: usize = 28;
/// Everything stacks in a bank, so this many kinds of thing. Slot numbers are sent as a `u8`.
pub const BANK_SLOTS: usize = 240;
/// The handcar's cargo bed.
pub const CARGO_SLOTS: usize = 12;
/// The most one stack holds.
pub const MAX_STACK: u32 = i32::MAX as u32;

/// Some of one item, by content id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: u32,
    pub count: u32,
}

/// A filled slot, as sent and saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotItem {
    pub slot: u8,
    pub item: u32,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    slots: Vec<Option<ItemStack>>,
}

impl Container {
    pub fn new(size: usize) -> Self {
        Self {
            slots: vec![None; size],
        }
    }

    pub fn get(&self, slot: usize) -> Option<ItemStack> {
        self.slots.get(slot).copied().flatten()
    }

    /// Put in all of `count`, or nothing. A stackable item has one stack; others take a slot each.
    pub fn add(&mut self, item: u32, count: u32, stackable: bool) -> bool {
        if count == 0 || count > MAX_STACK {
            return false;
        }
        if stackable {
            if let Some(stack) = self.slots.iter_mut().flatten().find(|s| s.item == item) {
                let Some(total) = stack.count.checked_add(count).filter(|&t| t <= MAX_STACK) else {
                    return false;
                };
                stack.count = total;
                return true;
            }
            let Some(empty) = self.slots.iter_mut().find(|s| s.is_none()) else {
                return false;
            };
            *empty = Some(ItemStack { item, count });
            return true;
        }
        if self.slots.iter().filter(|s| s.is_none()).count() < count as usize {
            return false;
        }
        for empty in self
            .slots
            .iter_mut()
            .filter(|s| s.is_none())
            .take(count as usize)
        {
            *empty = Some(ItemStack { item, count: 1 });
        }
        true
    }

    /// Put a stack in an empty slot. False if the slot is taken or there is no such slot.
    pub fn put(&mut self, slot: usize, stack: ItemStack) -> bool {
        match self.slots.get_mut(slot) {
            Some(empty @ None) => {
                *empty = Some(stack);
                true
            }
            _ => false,
        }
    }

    /// Empty a slot.
    pub fn take(&mut self, slot: usize) -> Option<ItemStack> {
        self.slots.get_mut(slot)?.take()
    }

    /// Move the item in `from` to `to`, swapping with whatever is there. Returns whether anything moved.
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from == to || to >= self.slots.len() || self.get(from).is_none() {
            return false;
        }
        self.slots.swap(from, to);
        true
    }

    /// Take up to `count` out of a slot. Returns how many came out.
    pub fn remove(&mut self, slot: usize, count: u32) -> u32 {
        let Some(held) = self.slots.get_mut(slot) else {
            return 0;
        };
        let Some(stack) = held else {
            return 0;
        };
        let taken = count.min(stack.count);
        stack.count -= taken;
        if stack.count == 0 {
            *held = None;
        }
        taken
    }

    /// How many more of an item [`Self::add`] would accept.
    pub fn room_for(&self, item: u32, stackable: bool) -> u32 {
        let free = self.slots.iter().filter(|s| s.is_none()).count();
        if !stackable {
            return free as u32;
        }
        match self.slots.iter().flatten().find(|s| s.item == item) {
            Some(stack) => MAX_STACK.saturating_sub(stack.count),
            None if free > 0 => MAX_STACK,
            None => 0,
        }
    }

    /// Move everything to the front, keeping its order.
    pub fn compact(&mut self) {
        self.slots.sort_by_key(Option::is_none); // stable
    }

    pub fn items(&self) -> Vec<SlotItem> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(slot, stack)| {
                stack.map(|s| SlotItem {
                    slot: slot as u8,
                    item: s.item,
                    count: s.count,
                })
            })
            .collect()
    }

    /// Rebuild from saved slots. Anything out of range, empty or doubled up is dropped.
    pub fn from_items(size: usize, items: &[SlotItem]) -> Self {
        let mut container = Self::new(size);
        for s in items.iter().filter(|s| s.count > 0) {
            if let Some(slot @ None) = container.slots.get_mut(usize::from(s.slot)) {
                *slot = Some(ItemStack {
                    item: s.item,
                    count: s.count,
                });
            }
        }
        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(c: &Container) -> Vec<(u8, u32, u32)> {
        c.items()
            .iter()
            .map(|s| (s.slot, s.item, s.count))
            .collect()
    }

    #[test]
    fn part_of_a_stack_can_be_taken() {
        let mut c = Container::new(3);
        c.add(7, 5, true);
        assert_eq!(c.remove(0, 2), 2);
        assert_eq!(held(&c), [(0, 7, 3)]);
        assert_eq!(c.remove(0, u32::MAX), 3, "no more than there is");
        assert_eq!(held(&c), []);
        assert_eq!((c.remove(0, 1), c.remove(9, 1)), (0, 0));
    }

    #[test]
    fn room_depends_on_whether_it_stacks() {
        let mut c = Container::new(3);
        c.add(1, 1, false);
        assert_eq!(c.room_for(2, false), 2, "a slot each");
        assert_eq!(c.room_for(2, true), MAX_STACK);
        c.add(7, MAX_STACK - 4, true);
        c.add(2, 1, false);
        assert_eq!(c.room_for(7, true), 4, "what the stack still holds");
        assert_eq!(c.room_for(9, true), 0, "no slot for a new stack");
        assert_eq!(c.room_for(9, false), 0);
    }

    #[test]
    fn compacting_closes_gaps_and_keeps_the_order() {
        let mut c = Container::new(5);
        for (slot, item) in [(1, 8), (3, 9), (4, 7)] {
            c.put(slot, ItemStack { item, count: 2 });
        }
        c.compact();
        assert_eq!(held(&c), [(0, 8, 2), (1, 9, 2), (2, 7, 2)]);
        assert!(c.add(5, 1, false), "the freed room is at the end");
        assert_eq!(c.get(3).map(|s| s.item), Some(5));
    }

    #[test]
    fn a_bank_fits_the_slot_numbers_that_are_sent() {
        assert_eq!(BANK_SLOTS, 240);
        assert!(BANK_SLOTS <= usize::from(u8::MAX));
    }

    #[test]
    fn a_stackable_item_keeps_to_one_stack() {
        let mut c = Container::new(4);
        assert!(c.add(7, 5, true));
        assert!(c.add(7, 3, true));
        assert_eq!(held(&c), [(0, 7, 8)]);
    }

    #[test]
    fn other_items_take_a_slot_each_or_none_at_all() {
        let mut c = Container::new(3);
        assert!(c.add(1, 2, false));
        assert_eq!(held(&c), [(0, 1, 1), (1, 1, 1)]);
        assert!(!c.add(2, 2, false), "only one slot is left");
        assert_eq!(held(&c), [(0, 1, 1), (1, 1, 1)]);
    }

    #[test]
    fn a_full_container_still_adds_to_a_stack_it_has() {
        let mut c = Container::new(2);
        assert!(c.add(7, 1, true));
        assert!(c.add(1, 1, false));
        assert!(c.add(7, 1, true));
        assert!(!c.add(8, 1, true));
        assert_eq!(held(&c), [(0, 7, 2), (1, 1, 1)]);
    }

    #[test]
    fn a_stack_stops_at_its_limit_and_nothing_is_added_past_it() {
        let mut c = Container::new(2);
        assert!(c.add(7, MAX_STACK, true));
        assert!(!c.add(7, 1, true));
        assert_eq!(held(&c), [(0, 7, MAX_STACK)]);
        assert!(!c.add(9, 0, true), "nothing is not an item");
    }

    #[test]
    fn items_move_to_empty_slots_and_swap_with_full_ones() {
        let mut c = Container::new(3);
        c.add(1, 1, false);
        c.add(2, 1, false);
        assert!(c.move_item(0, 2));
        assert_eq!(held(&c), [(1, 2, 1), (2, 1, 1)]);
        assert!(c.move_item(1, 2));
        assert_eq!(held(&c), [(1, 1, 1), (2, 2, 1)]);
        assert!(!c.move_item(0, 1), "an empty slot has nothing to move");
        assert!(!c.move_item(1, 1) && !c.move_item(1, 3) && !c.move_item(9, 0));
    }

    #[test]
    fn putting_needs_an_empty_slot_that_exists() {
        let mut c = Container::new(2);
        let stack = ItemStack { item: 3, count: 1 };
        assert!(c.put(1, stack));
        assert!(!c.put(1, ItemStack { item: 4, count: 1 }), "taken");
        assert!(!c.put(2, stack), "no such slot");
        assert_eq!(c.get(1), Some(stack));
    }

    #[test]
    fn taking_empties_the_slot() {
        let mut c = Container::new(2);
        c.add(7, 4, true);
        assert_eq!(c.take(0), Some(ItemStack { item: 7, count: 4 }));
        assert_eq!(c.take(0), None);
        assert_eq!(c.take(9), None);
    }

    #[test]
    fn saved_slots_come_back_and_nonsense_is_left_out() {
        let slot = |slot, item, count| SlotItem { slot, item, count };
        let c = Container::from_items(
            3,
            &[slot(2, 5, 1), slot(9, 5, 1), slot(0, 4, 0), slot(2, 6, 1)],
        );
        assert_eq!(held(&c), [(2, 5, 1)]);
    }
}
