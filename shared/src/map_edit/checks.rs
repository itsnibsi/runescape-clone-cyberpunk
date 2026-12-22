//! What is wrong with the document, rechecked only about what changed. The errors are the server's own (`check` is
//! what `load_maps` runs); the warnings are the editor's.

use super::{Document, Key, Square, label_of};
use crate::map::{Finding, check, file_name_of};
use std::collections::{BTreeMap, BTreeSet};

/// A change reaches what stands on the eight squares about it.
const TARGET_REACH: i32 = 1;
/// To check those, their neighbours' ground is needed too.
const GROUND_REACH: i32 = 2;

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

    /// Recheck what changed since last time.
    fn recheck(&mut self) {
        if self.touched.is_empty() {
            return;
        }
        let touched = std::mem::take(&mut self.touched);
        let spawn = self.spawn_square();
        let mut targets: BTreeSet<(i32, i32)> = BTreeSet::new();
        for &(x, y) in &touched {
            for dx in -TARGET_REACH..=TARGET_REACH {
                for dy in -TARGET_REACH..=TARGET_REACH {
                    targets.insert((x.saturating_add(dx), y.saturating_add(dy)));
                }
            }
        }
        // Whether there is one spawn or several is about every square that has one.
        targets.extend(
            self.squares
                .iter()
                .filter(|(_, s)| s.map.spawn.is_some())
                .map(|(key, _)| (key.0, key.1)),
        );
        let positions: BTreeSet<(i32, i32)> = self.squares.keys().map(|k| (k.0, k.1)).collect();
        let region: BTreeSet<(i32, i32)> = positions
            .into_iter()
            .filter(|&p| targets.iter().any(|&t| near(p, t, GROUND_REACH)))
            .collect();
        let picked = in_file_order(&self.squares, |key| region.contains(&(key.0, key.1)));
        let files: Vec<_> = picked
            .iter()
            .map(|(_, label, square)| (label.as_str(), &square.map))
            .collect();
        let findings = check(&files, &self.defs, spawn).findings;
        for target in &targets {
            self.found.remove(target);
        }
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
        problems.sort_by(|a, b| {
            (a.severity, a.square, a.tile, a.code, &a.message)
                .cmp(&(b.severity, b.square, b.tile, b.code, &b.message))
        });
        problems
    }
}
