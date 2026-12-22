//! The only way the document changes: small changes that each know their exact inverse, gathered into steps that can
//! be undone, and what a list of them means for whoever draws the map.

use super::{Document, Key, Square, Thing, ZoneDoc};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
#[expect(
    dead_code,
    reason = "the ground, height, spawn and zone edits come next"
)]
pub(super) enum Change {
    /// `index` is the place in the square's list of that kind.
    Insert {
        at: Key,
        index: usize,
        uid: u32,
        thing: Thing,
    },
    Remove {
        at: Key,
        index: usize,
        uid: u32,
        thing: Thing,
    },
    Replace {
        at: Key,
        index: usize,
        uid: u32,
        before: Thing,
        after: Thing,
    },
    Rows {
        at: Key,
        before: Vec<String>,
        after: Vec<String>,
    },
    Heights {
        at: Key,
        before: Vec<Vec<i16>>,
        after: Vec<Vec<i16>>,
    },
    Spawn {
        at: Key,
        before: Option<(i32, i32)>,
        after: Option<(i32, i32)>,
    },
    Create {
        at: Key,
        square: Box<Square>,
    },
    Delete {
        at: Key,
        square: Box<Square>,
    },
    Zones {
        before: Box<ZoneDoc>,
        after: Box<ZoneDoc>,
    },
}

impl Change {
    pub(super) fn inverse(&self) -> Change {
        match self.clone() {
            Change::Insert {
                at,
                index,
                uid,
                thing,
            } => Change::Remove {
                at,
                index,
                uid,
                thing,
            },
            Change::Remove {
                at,
                index,
                uid,
                thing,
            } => Change::Insert {
                at,
                index,
                uid,
                thing,
            },
            Change::Replace {
                at,
                index,
                uid,
                before,
                after,
            } => Change::Replace {
                at,
                index,
                uid,
                before: after,
                after: before,
            },
            Change::Rows { at, before, after } => Change::Rows {
                at,
                before: after,
                after: before,
            },
            Change::Heights { at, before, after } => Change::Heights {
                at,
                before: after,
                after: before,
            },
            Change::Spawn { at, before, after } => Change::Spawn {
                at,
                before: after,
                after: before,
            },
            Change::Create { at, square } => Change::Delete { at, square },
            Change::Delete { at, square } => Change::Create { at, square },
            Change::Zones { before, after } => Change::Zones {
                before: after,
                after: before,
            },
        }
    }
}

/// One thing that undo takes back.
#[derive(Clone, Debug)]
pub(super) struct Step {
    pub label: String,
    pub changes: Vec<Change>,
}

/// What changed in one square.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SquareDelta {
    pub at: Key,
    /// Entries now here that are new or changed, by uid.
    pub added: Vec<u32>,
    /// Entries that were here and are gone or changed. A changed one is in both lists.
    pub removed: Vec<u32>,
    pub ground: bool,
    pub heights: bool,
    pub spawn: bool,
}

/// What an edit changed, for redrawing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub squares: Vec<SquareDelta>,
    pub zones: bool,
    /// Where what was overwritten or thrown away was copied to, or empty.
    pub backup: String,
}

impl Delta {
    pub fn is_empty(&self) -> bool {
        self.squares.is_empty() && !self.zones
    }

    /// Every uid added, across squares.
    pub fn added(&self) -> impl Iterator<Item = u32> + '_ {
        self.squares.iter().flat_map(|s| s.added.iter().copied())
    }

    pub(super) fn of(changes: &[Change]) -> Delta {
        #[derive(Default)]
        struct Acc {
            added: BTreeSet<u32>,
            removed: BTreeSet<u32>,
            ground: bool,
            heights: bool,
            spawn: bool,
        }
        let mut squares: BTreeMap<Key, Acc> = BTreeMap::new();
        // By uid: whether it was there before these changes, and where it is now.
        let mut seen: BTreeMap<u32, (Option<Key>, Option<Key>)> = BTreeMap::new();
        let mut touch = |uid: u32, was: Option<Key>, now: Option<Key>| {
            seen.entry(uid).or_insert((was, None)).1 = now;
        };
        let mut zones = false;
        for change in changes {
            match change {
                Change::Insert { at, uid, .. } => touch(*uid, None, Some(*at)),
                Change::Remove { at, uid, .. } => touch(*uid, Some(*at), None),
                Change::Replace { at, uid, .. } => touch(*uid, Some(*at), Some(*at)),
                Change::Rows { at, .. } => squares.entry(*at).or_default().ground = true,
                Change::Heights { at, .. } => squares.entry(*at).or_default().heights = true,
                Change::Spawn { at, .. } => squares.entry(*at).or_default().spawn = true,
                Change::Create { at, square } => {
                    let acc = squares.entry(*at).or_default();
                    acc.ground = true;
                    acc.heights = !square.map.heights.is_empty();
                    for uid in square.uids.iter().flatten() {
                        touch(*uid, None, Some(*at));
                    }
                }
                Change::Delete { at, square } => {
                    let acc = squares.entry(*at).or_default();
                    acc.ground = true;
                    acc.heights = !square.map.heights.is_empty();
                    for uid in square.uids.iter().flatten() {
                        touch(*uid, Some(*at), None);
                    }
                }
                Change::Zones { .. } => zones = true,
            }
        }
        for (uid, (was, now)) in seen {
            if let Some(at) = was {
                squares.entry(at).or_default().removed.insert(uid);
            }
            if let Some(at) = now {
                squares.entry(at).or_default().added.insert(uid);
            }
        }
        Delta {
            squares: squares
                .into_iter()
                .map(|(at, acc)| SquareDelta {
                    at,
                    added: acc.added.into_iter().collect(),
                    removed: acc.removed.into_iter().collect(),
                    ground: acc.ground,
                    heights: acc.heights,
                    spawn: acc.spawn,
                })
                .collect(),
            zones,
            backup: String::new(),
        }
    }
}

impl Document {
    /// Make one change. Nothing else alters what the document holds.
    pub(super) fn apply(&mut self, change: &Change) {
        match change {
            Change::Insert {
                at,
                index,
                uid,
                thing,
            } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.insert(*index, *uid, thing.clone());
                    self.home.insert(*uid, (*at, thing.kind()));
                }
            }
            Change::Remove {
                at,
                index,
                uid,
                thing,
            } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.remove(*index, thing.kind());
                    self.home.remove(uid);
                }
            }
            Change::Replace {
                at, index, after, ..
            } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.replace(*index, after.clone());
                }
            }
            Change::Rows { at, after, .. } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.map.rows.clone_from(after);
                }
            }
            Change::Heights { at, after, .. } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.map.heights.clone_from(after);
                }
            }
            Change::Spawn { at, after, .. } => {
                if let Some(square) = self.squares.get_mut(at) {
                    square.map.spawn = *after;
                }
            }
            Change::Create { at, square } => {
                for (uid, kind) in square.entries() {
                    self.home.insert(uid, (*at, kind));
                }
                self.squares.insert(*at, (**square).clone());
            }
            Change::Delete { at, square } => {
                for (uid, _) in square.entries() {
                    self.home.remove(&uid);
                }
                self.squares.remove(at);
            }
            Change::Zones { after, .. } => self.zones = (**after).clone(),
        }
        self.note(change);
    }

    /// Make a change as part of the edit being built in `done`.
    pub(super) fn act(&mut self, change: Change, done: &mut Vec<Change>) {
        self.apply(&change);
        done.push(change);
    }

    /// Take back a half-built edit.
    pub(super) fn revert(&mut self, done: &[Change]) {
        for change in done.iter().rev() {
            self.apply(&change.inverse());
        }
    }

    /// Build an edit: all of it happens, as one step or as part of the open one, or none of it.
    pub(super) fn edit(
        &mut self,
        label: impl FnOnce(&Self, &[Change]) -> String,
        build: impl FnOnce(&mut Self, &mut Vec<Change>) -> Result<(), super::EditError>,
    ) -> Result<Delta, super::EditError> {
        let mut done = Vec::new();
        if let Err(error) = build(self, &mut done) {
            self.revert(&done);
            return Err(error);
        }
        if done.is_empty() {
            return Ok(Delta::default());
        }
        let delta = Delta::of(&done);
        self.redo.clear();
        if let Some(open) = &mut self.open {
            open.changes.append(&mut done);
            compact(&mut open.changes);
        } else {
            let label = label(self, &done);
            self.undo.push(Step {
                label,
                changes: done,
            });
            self.committed();
        }
        Ok(delta)
    }

    /// Edits until [`Self::commit`] are one step. Calls may nest; the outermost names it.
    pub fn begin(&mut self, label: &str) {
        self.depth += 1;
        if self.open.is_none() {
            self.open = Some(Step {
                label: label.to_string(),
                changes: Vec::new(),
            });
        }
    }

    pub fn commit(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        if self.depth == 0 {
            self.close();
        }
    }

    fn close(&mut self) {
        self.depth = 0;
        if let Some(step) = self.open.take()
            && !step.changes.is_empty()
        {
            self.undo.push(step);
            self.committed();
        }
    }

    /// Take back the open step.
    pub fn cancel(&mut self) -> Delta {
        self.depth = 0;
        let Some(step) = self.open.take() else {
            return Delta::default();
        };
        let back: Vec<Change> = step.changes.iter().rev().map(Change::inverse).collect();
        for change in &back {
            self.apply(change);
        }
        Delta::of(&back)
    }

    pub fn undo(&mut self) -> Delta {
        self.close();
        let Some(step) = self.undo.pop() else {
            return Delta::default();
        };
        let back: Vec<Change> = step.changes.iter().rev().map(Change::inverse).collect();
        for change in &back {
            self.apply(change);
        }
        self.redo.push(step);
        self.committed();
        Delta::of(&back)
    }

    pub fn redo(&mut self) -> Delta {
        self.close();
        let Some(step) = self.redo.pop() else {
            return Delta::default();
        };
        for change in &step.changes {
            self.apply(change);
        }
        let delta = Delta::of(&step.changes);
        self.undo.push(step);
        self.committed();
        delta
    }

    pub fn undo_label(&self) -> &str {
        self.undo.last().map_or("", |s| s.label.as_str())
    }

    pub fn redo_label(&self) -> &str {
        self.redo.last().map_or("", |s| s.label.as_str())
    }
}

/// A long brush stroke would keep a copy of a square's ground for every tile it passed: keep only where each square
/// started and where it is now.
fn compact(changes: &mut Vec<Change>) {
    let mut rows: BTreeMap<Key, usize> = BTreeMap::new();
    let mut heights: BTreeMap<Key, usize> = BTreeMap::new();
    let mut out: Vec<Change> = Vec::with_capacity(changes.len());
    for change in changes.drain(..) {
        match change {
            Change::Rows { at, before, after } => {
                if let Some(&i) = rows.get(&at)
                    && let Change::Rows { after: last, .. } = &mut out[i]
                {
                    *last = after;
                } else {
                    rows.insert(at, out.len());
                    out.push(Change::Rows { at, before, after });
                }
            }
            Change::Heights { at, before, after } => {
                if let Some(&i) = heights.get(&at)
                    && let Change::Heights { after: last, .. } = &mut out[i]
                {
                    *last = after;
                } else {
                    heights.insert(at, out.len());
                    out.push(Change::Heights { at, before, after });
                }
            }
            // A square that comes or goes takes its ground with it: nothing merges across that.
            Change::Create { at, square } => {
                rows.remove(&at);
                heights.remove(&at);
                out.push(Change::Create { at, square });
            }
            Change::Delete { at, square } => {
                rows.remove(&at);
                heights.remove(&at);
                out.push(Change::Delete { at, square });
            }
            other => out.push(other),
        }
    }
    *changes = out;
}
