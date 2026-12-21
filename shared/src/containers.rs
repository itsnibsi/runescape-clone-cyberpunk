//! The rows of item slots a character has, declared in `content/data/core/containers.toml`: the pack, the bank, what is
//! worn and what is fitted. [`Layout`] is what the engine reads from them. A slot is a place in its container; items
//! name the slot they fit (`wear.slot = "main_hand"`).
//!
//! The rules that are still Rust name two worn slots, [`MAIN_HAND`] (it holds the weapon) and [`AMMO`] (it holds a
//! pile that is shot); they go when combat becomes script (`docs/plans/2026-12-21-rework.md`, cut 4).

use crate::content::{ContainerDef, Defs, Stacking};

pub const INVENTORY: &str = "container.inventory";
pub const BANK: &str = "container.bank";
pub const EQUIPMENT: &str = "container.equipment";
pub const IMPLANTS: &str = "container.implants";

/// The worn slot that holds the weapon.
pub const MAIN_HAND: &str = "main_hand";
/// The worn slot that holds what is shot; the only one where things stack.
pub const AMMO: &str = "ammo";

/// How big each container is and what its slots are called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub inventory: usize,
    pub bank: usize,
    /// Whether everything stacks in the bank, so it holds one stack per kind of thing.
    pub bank_stacks_all: bool,
    /// Whether the bank has no gaps.
    pub bank_closes_gaps: bool,
    pub equipment: ContainerDef,
    pub implants: ContainerDef,
}

/// The shipped layout.
impl Default for Layout {
    fn default() -> Layout {
        Layout::shipped()
    }
}

impl Layout {
    /// The four containers of `defs`. Fails when one is missing or the engine's two named slots are not worn slots.
    pub fn new(defs: &Defs) -> Result<Layout, String> {
        let get = |key: &str| {
            defs.containers
                .get(key)
                .ok_or_else(|| format!("{key} must be declared"))
        };
        let equipment = get(EQUIPMENT)?.clone();
        for slot in [MAIN_HAND, AMMO] {
            if equipment.slot_named(slot).is_none() {
                return Err(format!("{EQUIPMENT} must have a slot called {slot}"));
            }
        }
        let implants = get(IMPLANTS)?.clone();
        if equipment.slots.is_empty() || implants.slots.is_empty() {
            return Err(format!("{EQUIPMENT} and {IMPLANTS} have named slots"));
        }
        Ok(Layout {
            inventory: get(INVENTORY)?.slot_count(),
            bank: get(BANK)?.slot_count(),
            bank_stacks_all: get(BANK)?.stacking == Stacking::All,
            bank_closes_gaps: get(BANK)?.closes_gaps,
            equipment,
            implants,
        })
    }

    /// The layout in `content/data/core/containers.toml`, read at build time: for a world built without content
    /// (tests, the simulation), so the layout has one source.
    pub fn shipped() -> Layout {
        #[derive(serde::Deserialize)]
        struct File {
            container: std::collections::BTreeMap<String, ContainerDef>,
        }
        let text = include_str!("../../content/data/core/containers.toml");
        let named = toml::from_str::<File>(text)
            .map(|f| f.container)
            .unwrap_or_default();
        let defs = Defs {
            containers: named
                .into_iter()
                .map(|(name, def)| (format!("container.{name}"), def))
                .collect(),
            ..Defs::default()
        };
        // A broken shipped file is `content-check`'s to report; here the layout is a bare pack.
        Layout::new(&defs).unwrap_or_else(|_| Layout {
            inventory: 28,
            bank: 240,
            bank_stacks_all: true,
            bank_closes_gaps: true,
            equipment: ContainerDef::default(),
            implants: ContainerDef::default(),
        })
    }

    /// The place of a worn slot by name.
    pub fn gear_slot(&self, name: &str) -> Option<usize> {
        self.equipment.slot_named(name)
    }

    /// The place of an implant slot by name.
    pub fn implant_slot(&self, name: &str) -> Option<usize> {
        self.implants.slot_named(name)
    }

    /// Where the weapon is worn.
    pub fn main_hand(&self) -> usize {
        self.gear_slot(MAIN_HAND).unwrap_or(0)
    }

    /// Where ammunition is worn.
    pub fn ammo(&self) -> usize {
        self.gear_slot(AMMO).unwrap_or(0)
    }

    /// Whether this worn slot holds a pile, so that more of the same goes on it.
    pub fn piles(&self, slot: usize) -> bool {
        let name = self.equipment.slots.get(slot);
        name.is_some_and(|name| self.equipment.piles.contains(name))
    }

    /// A slot's name as the player reads it: `main_hand` is "Main hand", `os_core` is "Os core".
    pub fn label(container: &ContainerDef, slot: usize) -> String {
        let name = container.slots.get(slot).map_or("", String::as_str);
        let mut words = name.split('_');
        let first = words.next().unwrap_or("");
        let mut label: String = first.chars().take(1).flat_map(char::to_uppercase).collect();
        label.push_str(first.get(1..).unwrap_or(""));
        for word in words {
            label.push(' ');
            label.push_str(word);
        }
        label
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test code: a panic is the failure report"
    )]
    use super::*;

    #[test]
    fn the_shipped_layout_is_the_pack_the_bank_what_is_worn_and_what_is_fitted() {
        let layout = Layout::shipped();
        assert_eq!((layout.inventory, layout.bank), (28, 240));
        assert!(layout.bank_stacks_all);
        assert_eq!(layout.equipment.slot_count(), 12);
        assert_eq!(layout.implants.slot_count(), 8);
        assert_eq!(layout.main_hand(), 5);
        assert_eq!(layout.ammo(), 10);
        assert!(layout.bank_closes_gaps);
        assert_eq!(
            (layout.piles(layout.ammo()), layout.piles(0)),
            (true, false)
        );
        assert_eq!(layout.gear_slot("head"), Some(0));
        assert_eq!(layout.implant_slot("os_core"), Some(7));
        assert_eq!(layout.gear_slot("tail"), None);
    }

    #[test]
    fn slots_read_as_words() {
        let layout = Layout::shipped();
        assert_eq!(Layout::label(&layout.equipment, 5), "Main hand");
        assert_eq!(Layout::label(&layout.implants, 7), "Os core");
        assert_eq!(Layout::label(&layout.implants, 99), "");
    }

    #[test]
    fn a_layout_without_the_weapon_slot_is_refused() {
        let mut defs = Defs::default();
        for (key, def) in [
            (
                INVENTORY,
                ContainerDef {
                    size: 28,
                    ..Default::default()
                },
            ),
            (
                BANK,
                ContainerDef {
                    size: 240,
                    ..Default::default()
                },
            ),
            (
                EQUIPMENT,
                ContainerDef {
                    slots: vec!["head".into(), "ammo".into()],
                    ..Default::default()
                },
            ),
            (
                IMPLANTS,
                ContainerDef {
                    slots: vec!["neural".into()],
                    ..Default::default()
                },
            ),
        ] {
            defs.containers.insert(key.into(), def);
        }
        assert!(Layout::new(&defs).unwrap_err().contains("main_hand"));
    }
}
