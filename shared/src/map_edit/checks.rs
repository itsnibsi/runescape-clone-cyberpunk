//! What is wrong with the document, rechecked only about what changed. The errors are the server's own (`check` is
//! what `load_maps` runs); the warnings are the editor's.

use super::{Document, Key, SIZE, Square, Tiles, label_of};
use crate::map::{Finding, check, file_name_of};
use std::collections::{BTreeMap, BTreeSet};

/// How far from a change something may be for the change to matter to it: more than any footprint or wander.
const MARGIN: i32 = 16;
/// To check a square, its neighbours' ground and footprints are needed too.
const GROUND_REACH: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub severity: Severity,
    /// A stable short name for the rule.
    pub code: &'static str,
    pub message: String,
    pub square: Option<Key>,
    pub tile: Option<(i32, i32)>,
    pub uid: Option<u32>,
}

fn near((x, y): (i32, i32), (tx, ty): (i32, i32), reach: i32) -> bool {
    x.abs_diff(tx) <= reach.unsigned_abs() && y.abs_diff(ty) <= reach.unsigned_abs()
}

/// The squares whose position is wanted, labelled and in the order the server reads their files.
pub(super) fn in_file_order(
    squares: &BTreeMap<Key, Square>,
    wanted: impl Fn(Key) -> bool,
) -> Vec<(Key, String, &Square)> {
    let mut picked: Vec<_> = squares
        .iter()
        .filter(|(key, _)| wanted(**key))
        .map(|(&key, square)| (key, label_of(key), square))
        .collect();
    picked.sort_by(|a, b| a.1.cmp(&b.1));
    picked
}

impl Document {
    /// The square that holds the world's spawn: the first in file name order that has one.
    pub(super) fn spawn_square(&self) -> Option<Key> {
        self.squares
            .iter()
            .filter(|(_, s)| s.map.spawn.is_some())
            .map(|(&key, _)| key)
            .min_by_key(|&(sx, sy, level)| file_name_of(sx, sy, level))
    }

    fn problem(&self, finding: Finding, severity: Severity) -> Problem {
        let uid = finding
            .square
            .zip(finding.entry)
            .and_then(|(key, (kind, index))| {
                self.squares.get(&key)?.uids(kind).get(index).copied()
            });
        let message = match &finding.key {
            Some(key) => format!("{key}: {}", finding.message),
            None => finding.message,
        };
        Problem {
            severity,
            code: finding.code,
            message,
            square: finding.square,
            tile: finding.tile,
            uid,
        }
    }

    /// The square positions whose findings a change may have altered.
    fn targets(&self, touched: &BTreeSet<Tiles>) -> BTreeSet<(i32, i32)> {
        let mut targets = BTreeSet::new();
        let widened: Vec<Tiles> = touched
            .iter()
            .map(|t| Tiles {
                x: t.x.saturating_sub(MARGIN),
                y: t.y.saturating_sub(MARGIN),
                width: t.width.saturating_add(2 * MARGIN),
                length: t.length.saturating_add(2 * MARGIN),
            })
            .collect();
        for t in &widened {
            let east = t.x.saturating_add(t.width - 1).div_euclid(SIZE);
            let north = t.y.saturating_add(t.length - 1).div_euclid(SIZE);
            for x in t.x.div_euclid(SIZE)..=east {
                for y in t.y.div_euclid(SIZE)..=north {
                    targets.insert((x, y));
                }
            }
        }
        // A route or a wander from further off may cross what changed.
        for (key, square) in &self.squares {
            let crosses = square.map.npcs.iter().any(|npc| {
                if npc.route.is_empty() {
                    return false;
                }
                let stops = [(npc.x, npc.y)]
                    .into_iter()
                    .chain(npc.route.iter().copied());
                let (mut low, mut high) = ((npc.x, npc.y), (npc.x, npc.y));
                for (x, y) in stops {
                    low = (low.0.min(x), low.1.min(y));
                    high = (high.0.max(x), high.1.max(y));
                }
                let path = Tiles {
                    x: low.0,
                    y: low.1,
                    width: high.0.saturating_sub(low.0).saturating_add(1),
                    length: high.1.saturating_sub(low.1).saturating_add(1),
                };
                widened.iter().any(|t| t.overlaps(&path))
            });
            if crosses {
                targets.insert((key.0, key.1));
            }
        }
        // Whether there is one spawn or several is about every square that has one, or had a complaint about it.
        let spawns = || self.squares.iter().filter(|(_, s)| s.map.spawn.is_some());
        if spawns().count() > 1 {
            targets.extend(spawns().map(|(key, _)| (key.0, key.1)));
        }
        targets.extend(
            self.found
                .iter()
                .filter(|(_, found)| found.iter().any(|f| f.code == "spawn_count"))
                .map(|(&position, _)| position),
        );
        targets
    }

    /// Recheck what changed since last time.
    fn recheck(&mut self) {
        if self.touched.is_empty() {
            return;
        }
        let touched = std::mem::take(&mut self.touched);
        let spawn = self.spawn_square();
        let targets = self.targets(&touched);
        let picked = in_file_order(&self.squares, |key| {
            targets
                .iter()
                .any(|&t| near((key.0, key.1), t, GROUND_REACH))
        });
        let files: Vec<_> = picked
            .iter()
            .map(|(_, label, square)| (label.as_str(), &square.map))
            .collect();
        let checked = check(&files, &self.defs, spawn);
        let findings = checked.findings;
        let warned = self.warnings(&picked, &targets, checked.collision, spawn);
        for target in &targets {
            self.found.remove(target);
            self.warned.remove(target);
        }
        self.warned.extend(warned);
        for finding in findings {
            let Some((x, y, _)) = finding.square else {
                continue;
            };
            if targets.contains(&(x, y)) {
                self.found.entry((x, y)).or_default().push(finding);
            }
        }
    }

    /// Everything wrong with the maps as they are now: errors first, then by square.
    pub fn problems(&mut self) -> Vec<Problem> {
        self.recheck();
        let mut problems: Vec<Problem> = self
            .found
            .values()
            .flatten()
            .map(|f| self.problem(f.clone(), Severity::Error))
            .collect();
        if self.spawn_square().is_none() && !self.squares.is_empty() {
            let finding = Finding::about_maps("spawn_count", "no player spawn in any map");
            problems.push(self.problem(finding, Severity::Error));
        }
        problems.extend(
            self.warned
                .values()
                .flatten()
                .map(|f| self.problem(f.clone(), Severity::Warning)),
        );
        for &key in &self.odd {
            let message = format!(
                "{} was laid out or commented by hand, which saving will not keep",
                label_of(key)
            );
            let mut finding = Finding::about_maps("not_canonical", message);
            finding.square = Some(key);
            problems.push(self.problem(finding, Severity::Warning));
        }
        let conditional = self.squares.values().any(|s| {
            s.map.objects.iter().any(|o| o.var.is_some())
                || s.map.npcs.iter().any(|n| n.var.is_some())
        });
        if conditional {
            let message =
                "the game does not apply \"appears when\" yet: it shows and blocks everything";
            let finding = Finding::about_maps("conditions_ignored", message);
            problems.push(self.problem(finding, Severity::Warning));
        }
        problems.sort_by(|a, b| {
            (a.severity, a.square, a.tile, a.code, &a.message)
                .cmp(&(b.severity, b.square, b.tile, b.code, &b.message))
        });
        problems
    }
}
