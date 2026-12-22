//! Edits of entries: place, erase, move, turn and set fields. With the mirror on, each applies to the twin too.

use super::change::{Change, Delta};
use super::{Document, EditError, Mirror, Motion, Thing, Tiles, key_of};
use crate::content::Defs;
use crate::map::EntryKind;
use std::collections::BTreeSet;

/// Which kinds of entry to look for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kinds {
    pub objects: bool,
    pub npcs: bool,
    pub items: bool,
}

impl Kinds {
    pub const ALL: Kinds = Kinds {
        objects: true,
        npcs: true,
        items: true,
    };

    pub fn has(self, kind: EntryKind) -> bool {
        match kind {
            EntryKind::Object => self.objects,
            EntryKind::Npc => self.npcs,
            EntryKind::Item => self.items,
        }
    }
}

/// The fields to change on one entry; `None` leaves a field alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    pub key: Option<String>,
    pub tile: Option<(i32, i32)>,
    pub level: Option<i16>,
    pub rot: Option<u8>,
    pub nudge: Option<(i16, i16)>,
    pub yaw: Option<i16>,
    pub scale: Option<u16>,
    /// `Some(None)` takes the condition off.
    pub var: Option<Option<String>>,
    pub from: Option<Option<i32>>,
    pub until: Option<Option<i32>>,
    pub wander: Option<u8>,
    pub route: Option<Vec<(i32, i32)>>,
}

impl Fields {
    fn apply_condition(
        &self,
        var: &mut Option<String>,
        from: &mut Option<i32>,
        until: &mut Option<i32>,
    ) {
        if let Some(new) = &self.var {
            var.clone_from(new);
        }
        *from = self.from.unwrap_or(*from);
        *until = self.until.unwrap_or(*until);
    }

    fn applied(&self, thing: &Thing) -> Result<Thing, EditError> {
        let mut out = thing.clone();
        if let Some(key) = &self.key {
            out.set_key(key);
        }
        if let Some(tile) = self.tile {
            out.set_tile(tile);
        }
        if let Some(level) = self.level {
            out.set_level(level);
        }
        let wrong = |field: &str, what: &str| Err(EditError::new(format!("{what} has no {field}")));
        let object = self.rot.is_some()
            || self.nudge.is_some()
            || self.yaw.is_some()
            || self.scale.is_some();
        let npc = self.wander.is_some() || self.route.is_some();
        match &mut out {
            Thing::Object(o) => {
                if npc {
                    return wrong("wander or route", "an object");
                }
                o.rot = self.rot.unwrap_or(o.rot);
                o.nudge = self.nudge.unwrap_or(o.nudge);
                o.yaw = self.yaw.unwrap_or(o.yaw);
                o.scale = self.scale.unwrap_or(o.scale);
                self.apply_condition(&mut o.var, &mut o.from, &mut o.until);
            }
            Thing::Npc(n) => {
                if object {
                    return wrong("turn, nudge, yaw or scale", "a person");
                }
                n.wander = self.wander.unwrap_or(n.wander);
                self.apply_condition(&mut n.var, &mut n.from, &mut n.until);
                if let Some(route) = &self.route {
                    n.route.clone_from(route);
                }
            }
            Thing::Item(_) => {
                if object
                    || npc
                    || self.var.is_some()
                    || self.from.is_some()
                    || self.until.is_some()
                {
                    return wrong("field but key, tile and level", "an item");
                }
            }
        }
        Ok(out)
    }
}

/// What a thing is called in an undo label.
pub(super) fn name_of(defs: &Defs, key: &str) -> String {
    let name = defs
        .objects
        .get(key)
        .and_then(|d| d.name.clone())
        .or_else(|| defs.npcs.get(key).map(|d| d.name.clone()))
        .or_else(|| defs.items.get(key).map(|d| d.name.clone()));
    name.unwrap_or_else(|| short_name(key)).to_lowercase()
}

/// The key without its kind, with spaces: what to call a thing that has no name.
pub fn short_name(key: &str) -> String {
    let tail = key.split_once('.').map_or(key, |(_, tail)| tail);
    tail.replace('_', " ")
}

/// "3 things", or the name of the one.
pub(super) fn counted(document: &Document, done: &[Change]) -> String {
    let mut keys = Vec::new();
    for change in done {
        match change {
            Change::Insert { uid, thing, .. } | Change::Remove { uid, thing, .. } => {
                keys.push((*uid, thing.key()));
            }
            Change::Replace { uid, after, .. } => keys.push((*uid, after.key())),
            _ => {}
        }
    }
    keys.sort_unstable();
    keys.dedup_by_key(|(uid, _)| *uid);
    match keys.as_slice() {
        [(_, key)] => name_of(&document.defs, key),
        _ => format!("{} things", keys.len()),
    }
}

pub(super) fn labelled(verb: &'static str) -> impl FnOnce(&Document, &[Change]) -> String {
    move |document, done| format!("{verb} {}", counted(document, done))
}

impl Document {
    /// Whether this entry can be in the document at all. What can but breaks a rule is left to the checks.
    pub(super) fn validate(&self, thing: &Thing) -> Result<(), EditError> {
        let key = thing.key();
        let known = match thing {
            Thing::Object(_) => self.defs.objects.contains_key(key),
            Thing::Npc(_) => self.defs.npcs.contains_key(key),
            Thing::Item(_) => self.defs.items.contains_key(key),
        };
        if !known {
            let kind = match thing.kind() {
                EntryKind::Object => "object",
                EntryKind::Npc => "npc",
                EntryKind::Item => "item",
            };
            return Err(EditError::new(format!("there is no {kind} {key:?}")));
        }
        if thing.rot() > 3 {
            return Err(EditError::new("rot must be 0 to 3"));
        }
        self.require_square(thing.tile(), thing.level())
    }

    pub(super) fn require_square(&self, tile: (i32, i32), level: i16) -> Result<(), EditError> {
        let key = key_of(tile, level);
        if self.squares.contains_key(&key) {
            Ok(())
        } else {
            Err(EditError::new(format!(
                "there is no square at {}, {} on level {level}; create it first",
                key.0, key.1
            )))
        }
    }

    /// The walls standing on the edge `wall` stands on, at any of the values it does.
    fn walls_like(&self, wall: &Thing) -> Vec<(u32, Thing)> {
        let Some(edge) = wall.edge(&self.defs) else {
            return Vec::new();
        };
        let (x, y) = wall.tile();
        let near = Tiles {
            x: x.saturating_sub(1),
            y: y.saturating_sub(1),
            width: 3,
            length: 3,
        };
        let mut found = self.things_in(near, wall.level());
        found.retain(|(_, t)| {
            t.edge(&self.defs) == Some(edge) && t.condition().coexists(&wall.condition())
        });
        found
    }

    pub(super) fn remove_entry(&mut self, uid: u32, done: &mut Vec<Change>) {
        let Some((at, thing)) = self.get(uid) else {
            return;
        };
        let Some(index) = self
            .squares
            .get(&at)
            .and_then(|s| s.index(thing.kind(), uid))
        else {
            return;
        };
        let change = Change::Remove {
            at,
            index,
            uid,
            thing,
        };
        self.act(change, done);
    }

    fn append(&mut self, uid: u32, thing: Thing, done: &mut Vec<Change>) {
        let at = key_of(thing.tile(), thing.level());
        let index = self.squares.get(&at).map_or(0, |s| s.len(thing.kind()));
        let change = Change::Insert {
            at,
            index,
            uid,
            thing,
        };
        self.act(change, done);
    }

    /// Add one entry. A wall takes the place of what stood on its edge; an object already there is not added again.
    fn insert_new(&mut self, thing: Thing, done: &mut Vec<Change>) -> Result<(), EditError> {
        self.validate(&thing)?;
        if let Thing::Object(o) = &thing {
            let near = self.things_in(thing.tiles(&self.defs), thing.level());
            let there = near.iter().any(|(_, t)| {
                matches!(t, Thing::Object(p)
                    if p.key == o.key && (p.x, p.y, p.rot) == (o.x, o.y, o.rot)
                        && p.condition().coexists(&o.condition()))
            });
            if there {
                return Ok(());
            }
            for (uid, _) in self.walls_like(&thing) {
                self.remove_entry(uid, done);
            }
        }
        let uid = self.new_uid();
        self.append(uid, thing, done);
        Ok(())
    }

    /// Add entries, with their twins under the mirror. The new uids are in the delta.
    pub(super) fn add_things(
        &mut self,
        things: &[Thing],
        done: &mut Vec<Change>,
    ) -> Result<(), EditError> {
        for thing in things {
            self.insert_new(thing.clone(), done)?;
            for twin in self.mirror.twins(thing, &self.defs) {
                self.insert_new(twin, done)?;
            }
        }
        Ok(())
    }

    pub fn place(&mut self, things: &[Thing]) -> Result<Delta, EditError> {
        self.edit(labelled("Place"), |d, done| d.add_things(things, done))
    }

    /// The uids of the entries standing where the mirror would put twins of these, that are not among them.
    pub fn twins(&self, uids: &[u32]) -> Vec<u32> {
        let selected: BTreeSet<u32> = uids.iter().copied().collect();
        let mut twins = BTreeSet::new();
        for &uid in uids {
            let Some((_, thing)) = self.get(uid) else {
                continue;
            };
            for motions in self.mirror.images() {
                let image = Mirror::thing(&motions, &thing, &self.defs);
                if let Some(found) = self.standing(&thing, &image, |u| !selected.contains(&u)) {
                    twins.insert(found);
                }
            }
        }
        twins.into_iter().collect()
    }

    /// The entry that is `image`, the mirror of `thing`: none if `thing` is its own.
    fn standing(&self, thing: &Thing, image: &Thing, free: impl Fn(u32) -> bool) -> Option<u32> {
        if thing.covers(image, &self.defs) {
            return None;
        }
        self.things_in(image.tiles(&self.defs), image.level())
            .into_iter()
            .find(|(uid, t)| free(*uid) && t.key() == image.key() && t.same_spot(image, &self.defs))
            .map(|(uid, _)| uid)
    }

    /// Change the entries, and their twins to match; `to` answers what each becomes, `None` for gone.
    pub(super) fn transform(
        &mut self,
        uids: &[u32],
        done: &mut Vec<Change>,
        to: impl Fn(&Document, &Thing) -> Result<Option<Thing>, EditError>,
    ) -> Result<(), EditError> {
        let selected: BTreeSet<u32> = uids.iter().copied().collect();
        let mut planned = BTreeSet::new();
        let mut plan: Vec<(u32, Option<Thing>)> = Vec::new();
        for &uid in uids {
            if !planned.insert(uid) {
                continue;
            }
            let Some((_, thing)) = self.get(uid) else {
                return Err(EditError::new(format!("there is no entry {uid}")));
            };
            let becomes = to(self, &thing)?;
            plan.push((uid, becomes.clone()));
            for motions in self.mirror.images() {
                let image = Mirror::thing(&motions, &thing, &self.defs);
                let free = |u: u32| !selected.contains(&u) && !planned.contains(&u);
                let Some(twin) = self.standing(&thing, &image, free) else {
                    continue;
                };
                planned.insert(twin);
                // A twin moved onto the mirror would double what it mirrors: it goes.
                let twin_becomes = becomes
                    .as_ref()
                    .map(|new| (new, Mirror::thing(&motions, new, &self.defs)))
                    .filter(|(new, image)| !new.covers(image, &self.defs))
                    .map(|(_, image)| image);
                plan.push((twin, twin_becomes));
            }
        }
        self.carry_out(&plan, done)
    }

    fn carry_out(
        &mut self,
        plan: &[(u32, Option<Thing>)],
        done: &mut Vec<Change>,
    ) -> Result<(), EditError> {
        for thing in plan.iter().filter_map(|(_, t)| t.as_ref()) {
            self.validate(thing)?;
        }
        // Walls arriving on an edge take it from whatever stays behind there.
        let moving: BTreeSet<u32> = plan.iter().map(|(uid, _)| *uid).collect();
        for (uid, thing) in plan {
            let Some(thing) = thing else { continue };
            if self.get(*uid).is_some_and(|(_, old)| old == *thing) {
                continue;
            }
            for (other, _) in self.walls_like(thing) {
                if !moving.contains(&other) {
                    self.remove_entry(other, done);
                }
            }
        }
        for (uid, thing) in plan {
            let Some((at, before)) = self.get(*uid) else {
                continue;
            };
            let Some(after) = thing else {
                self.remove_entry(*uid, done);
                continue;
            };
            if *after == before {
                continue;
            }
            if key_of(after.tile(), after.level()) == at {
                let index = self
                    .squares
                    .get(&at)
                    .and_then(|s| s.index(before.kind(), *uid));
                let Some(index) = index else { continue };
                let change = Change::Replace {
                    at,
                    index,
                    uid: *uid,
                    before,
                    after: after.clone(),
                };
                self.act(change, done);
            } else {
                self.remove_entry(*uid, done);
                self.append(*uid, after.clone(), done);
            }
        }
        Ok(())
    }

    pub fn erase(&mut self, uids: &[u32]) -> Result<Delta, EditError> {
        self.edit(labelled("Erase"), |d, done| {
            d.transform(uids, done, |_, _| Ok(None))
        })
    }

    pub fn move_by(
        &mut self,
        uids: &[u32],
        by: (i32, i32),
        level_by: i16,
    ) -> Result<Delta, EditError> {
        let moved = |(x, y): (i32, i32)| (x.saturating_add(by.0), y.saturating_add(by.1));
        self.edit(labelled("Move"), |d, done| {
            d.transform(uids, done, |_, thing| {
                let mut out = thing.clone();
                out.set_tile(moved(out.tile()));
                out.set_level(out.level().saturating_add(level_by));
                if let Thing::Npc(n) = &mut out {
                    n.route.iter_mut().for_each(|stop| *stop = moved(*stop));
                }
                Ok(Some(out))
            })
        })
    }

    /// Quarter turns counter-clockwise about a doubled pivot.
    pub fn rotate(
        &mut self,
        uids: &[u32],
        turns: i32,
        pivot2: (i32, i32),
    ) -> Result<Delta, EditError> {
        let motion = Motion::about(pivot2);
        let turns = turns.rem_euclid(4);
        self.edit(labelled("Turn"), |d, done| {
            d.transform(uids, done, |d, thing| {
                Ok(Some(
                    (0..turns).fold(thing.clone(), |t, _| motion.apply(&t, &d.defs)),
                ))
            })
        })
    }

    pub fn set_fields(&mut self, uid: u32, fields: &Fields) -> Result<Delta, EditError> {
        self.edit(labelled("Change"), |d, done| {
            d.transform(&[uid], done, |_, thing| fields.applied(thing).map(Some))
        })
    }
}
