//! What the editor asks before it edits: what there is to place, and whether it would fit.

use super::checks::in_file_order;
use super::{Document, Thing, Tiles, key_of, short_name};
use crate::content::ObjectShape;
use crate::map::{EntryKind, Finding, MapSquare, check};
use std::collections::BTreeMap;

/// One thing that can be placed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueItem {
    pub kind: EntryKind,
    pub key: String,
    pub name: String,
    pub category: String,
    pub model: String,
    pub width: u8,
    pub length: u8,
    pub wall: bool,
    pub blocks_walk: bool,
    /// Tiles a side, for people.
    pub size: u8,
    pub examine: String,
    pub options: Vec<String>,
}

/// The words of a key, each with a capital: what to call scenery, which has no name.
fn pretty(key: &str) -> String {
    let words: Vec<String> = short_name(key)
        .split_whitespace()
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(letters).collect()
            })
        })
        .collect();
    words.join(" ")
}

fn kind_order(kind: EntryKind) -> u8 {
    match kind {
        EntryKind::Object => 0,
        EntryKind::Npc => 1,
        EntryKind::Item => 2,
    }
}

impl Document {
    /// Everything that can be placed, in order of kind, category and name.
    pub fn catalogue(&self) -> Vec<CatalogueItem> {
        let defs = &self.defs;
        let objects = defs.objects.iter().map(|(key, d)| CatalogueItem {
            kind: EntryKind::Object,
            key: key.clone(),
            name: d.name.clone().unwrap_or_else(|| pretty(key)),
            category: d.category.clone(),
            model: d.model.clone(),
            width: d.width,
            length: d.length,
            wall: d.shape == ObjectShape::Wall,
            blocks_walk: d.blocks_walk,
            size: 1,
            examine: d.examine.clone().unwrap_or_default(),
            options: d.options.clone(),
        });
        let npcs = defs.npcs.iter().map(|(key, d)| {
            let category = if d.combat_level.is_some_and(|level| level > 0) {
                "fighters"
            } else if d.model.starts_with("creatures/") {
                "creatures"
            } else {
                "people"
            };
            CatalogueItem {
                kind: EntryKind::Npc,
                key: key.clone(),
                name: d.name.clone(),
                category: category.into(),
                model: d.model.clone(),
                width: d.size,
                length: d.size,
                wall: false,
                blocks_walk: false,
                size: d.size,
                examine: d.examine.clone(),
                options: d.options.clone(),
            }
        });
        let items = defs.items.iter().map(|(key, d)| {
            let category = if d.implant.is_some() {
                "implants"
            } else if d.wear.is_some() {
                "gear"
            } else if d.heal > 0 {
                "food"
            } else if d.actions.is_empty() {
                "materials"
            } else {
                "tools"
            };
            CatalogueItem {
                kind: EntryKind::Item,
                key: key.clone(),
                name: d.name.clone(),
                category: category.into(),
                model: d.model.clone(),
                width: 1,
                length: 1,
                wall: false,
                blocks_walk: false,
                size: 1,
                examine: d.examine.clone(),
                options: d.actions.clone(),
            }
        });
        let mut all: Vec<CatalogueItem> = objects.chain(npcs).chain(items).collect();
        all.sort_by_cached_key(|c| {
            (
                kind_order(c.kind),
                c.category.clone(),
                c.name.to_lowercase(),
                c.key.clone(),
            )
        });
        all
    }

    /// For each thing, why it could not be placed, or nothing: what the server's checks would newly say if all of
    /// them were.
    pub fn check_place(&self, things: &[Thing]) -> Vec<String> {
        let mut why: Vec<String> = things
            .iter()
            .map(|thing| self.validate(thing).err().map_or_else(String::new, |e| e.0))
            .collect();
        // Only the squares about what is placed, and their ground.
        let near: Vec<(i32, i32)> = things
            .iter()
            .zip(&why)
            .filter(|(_, why)| why.is_empty())
            .map(|(thing, _)| {
                let key = key_of(thing.tile(), thing.level());
                (key.0, key.1)
            })
            .collect();
        if near.is_empty() {
            return why;
        }
        let picked = in_file_order(&self.squares, |key| {
            near.iter()
                .any(|&(x, y)| key.0.abs_diff(x) <= 2 && key.1.abs_diff(y) <= 2)
        });
        let mut maps: Vec<MapSquare> = picked.iter().map(|(_, _, s)| s.map.clone()).collect();
        let labels: Vec<&str> = picked.iter().map(|(_, label, _)| label.as_str()).collect();
        let spawn = self.spawn_square();
        let run = |maps: &[MapSquare]| -> Vec<Finding> {
            let files: Vec<_> = labels.iter().copied().zip(maps).collect();
            check(&files, &self.defs, spawn).findings
        };

        // A wall takes the place of what stands on its edge.
        for (thing, why) in things.iter().zip(&why) {
            let Some(taken) = thing.edge(&self.defs).filter(|_| why.is_empty()) else {
                continue;
            };
            for map in maps.iter_mut().filter(|m| m.level == thing.level()) {
                map.objects
                    .retain(|o| Thing::Object(o.clone()).edge(&self.defs) != Some(taken));
            }
        }
        let mut before: BTreeMap<String, usize> = BTreeMap::new();
        for finding in run(&maps) {
            *before.entry(finding.to_error().to_string()).or_default() += 1;
        }
        for (thing, why) in things.iter().zip(&why) {
            let key = key_of(thing.tile(), thing.level());
            let target = picked.iter().position(|(k, _, _)| *k == key);
            let Some(map) = target.filter(|_| why.is_empty()).map(|i| &mut maps[i]) else {
                continue;
            };
            match thing.clone() {
                // The same object already there is not placed again.
                Thing::Object(o) => {
                    if !map.objects.contains(&o) {
                        map.objects.push(o);
                    }
                }
                Thing::Npc(n) => map.npcs.push(n),
                Thing::Item(i) => map.items.push(i),
            }
        }
        for finding in run(&maps) {
            let count = before.entry(finding.to_error().to_string()).or_default();
            if *count > 0 {
                *count -= 1;
                continue;
            }
            let Some(tile) = finding.tile else {
                continue;
            };
            let level = finding.square.map_or(0, |s| s.2);
            // Blame the thing on that tile; failing that, one whose footprint meets what is there.
            let on = |wide: i32| {
                things.iter().position(|t| {
                    t.level() == level
                        && t.tiles(&self.defs).overlaps(&Tiles {
                            x: tile.0 - wide,
                            y: tile.1 - wide,
                            width: 1 + 2 * wide,
                            length: 1 + 2 * wide,
                        })
                })
            };
            if let Some(index) = on(0).or_else(|| on(4))
                && why[index].is_empty()
            {
                why[index] = finding.message;
            }
        }
        why
    }
}
