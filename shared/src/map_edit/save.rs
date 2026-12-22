//! The document and the disk: saving without overwriting what someone else wrote, and reading again what they did.

use super::change::{Change, Delta};
use super::{
    Base, Document, FileStyle, Key, Part, Problem, Severity, ZoneDoc, label_of, read_square,
    write_square,
};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// What the zones file is called in lists of files.
const ZONES: &str = "zones.toml";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveReport {
    pub ok: bool,
    /// The files written or removed, as `maps/0_0.toml`.
    pub written: Vec<String>,
    pub error: String,
    pub problems: Vec<Problem>,
    /// Files that changed on disk since they were read: nothing is written over them.
    pub conflicts: Vec<String>,
    /// Where what was overwritten was copied to, or empty.
    pub backup: String,
}

/// The file's text, `None` if there is no file.
pub(super) fn read_if_there(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Write through a temporary file, so that a crash leaves either the old file or the new.
pub(super) fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|e| {
            // Best effort: what matters is the error already in hand.
            let _ = fs::remove_file(&temporary);
            format!("cannot write {}: {e}", path.display())
        })
}

/// A new folder under `dir` named for this moment.
pub(super) fn timestamped(dir: &Path, what: &str) -> Result<PathBuf, String> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let mut path = dir.join(format!("{what}-{millis}"));
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = dir.join(format!("{what}-{millis}-{n}"));
    }
    fs::create_dir_all(path.join("maps"))
        .map_err(|e| format!("cannot make {}: {e}", path.display()))?;
    Ok(path)
}

impl Document {
    pub(super) fn map_path(&self, key: Key) -> PathBuf {
        self.root.join(label_of(key))
    }

    pub(super) fn zones_path(&self) -> PathBuf {
        self.root.join(ZONES)
    }

    /// Whether the zones differ from disk.
    pub fn zones_dirty(&self) -> bool {
        self.zones != self.zones_base.1
    }

    /// Whether the disk differs from what was read for this square.
    fn moved_on(&self, key: Key) -> Result<bool, String> {
        let now = read_if_there(&self.map_path(key))?;
        Ok(self.is_stale(Part::Square(key))
            || now.as_deref() != self.base.get(&key).map(|b| b.text.as_str()))
    }

    fn zones_moved_on(&self) -> Result<bool, String> {
        let now = read_if_there(&self.zones_path())?;
        Ok(self.is_stale(Part::Zones) || now != self.zones_base.0)
    }

    /// The squares whose files changed, appeared or went since they were read.
    pub fn changed_on_disk(&self) -> Vec<Key> {
        let mut keys: BTreeSet<Key> = self
            .squares
            .keys()
            .chain(self.base.keys())
            .copied()
            .collect();
        for path in super::map_files(&self.root).unwrap_or_default() {
            if let Ok((_, map)) = read_square(&path) {
                keys.insert((map.square.0, map.square.1, map.level));
            }
        }
        keys.into_iter()
            .filter(|&key| self.moved_on(key).unwrap_or(true))
            .collect()
    }

    /// Write what differs. Refused, writing nothing, if a file to be written changed on disk, or if there are errors
    /// and `force` is not set.
    pub fn save(&mut self, force: bool) -> SaveReport {
        self.write_out(force, false)
    }

    /// Write what differs over what changed on disk, having copied the disk's versions to the recovery folder.
    pub fn save_over(&mut self) -> SaveReport {
        self.write_out(true, true)
    }

    fn write_out(&mut self, force: bool, over: bool) -> SaveReport {
        let mut report = SaveReport {
            problems: self.problems(),
            ..SaveReport::default()
        };
        match self.try_write(force, over, &mut report) {
            Ok(()) => report.ok = true,
            Err(error) => report.error = error,
        }
        self.journal_all_later();
        self.committed();
        report
    }

    fn try_write(
        &mut self,
        force: bool,
        over: bool,
        report: &mut SaveReport,
    ) -> Result<(), String> {
        let dirty = self.dirty();
        let zones = self.zones_dirty();
        let mut conflicting = Vec::new();
        for &key in &dirty {
            if self.moved_on(key)? {
                conflicting.push(key);
            }
        }
        let zones_conflict = zones && self.zones_moved_on()?;
        report.conflicts = conflicting.iter().map(|&k| label_of(k)).collect();
        if zones_conflict {
            report.conflicts.push(ZONES.into());
        }
        if !report.conflicts.is_empty() {
            if !over {
                return Err("changed on disk since it was read".into());
            }
            report.backup = self.back_up_disk(&conflicting, zones_conflict)?;
        }
        let errors = report
            .problems
            .iter()
            .filter(|p| p.severity == Severity::Error)
            .count();
        if errors > 0 && !force {
            return Err(format!("the maps have {errors} errors"));
        }
        for key in dirty {
            let path = self.map_path(key);
            if let Some(square) = self.squares.get(&key) {
                let text = write_square(&square.map, &square.style);
                write_whole(&path, &text)?;
                let map = square.map.clone();
                self.base.insert(key, Base { text, map });
                self.odd.remove(&key);
            } else {
                match fs::remove_file(&path) {
                    Err(e) if e.kind() != ErrorKind::NotFound => {
                        return Err(format!("cannot remove {}: {e}", path.display()));
                    }
                    _ => {}
                }
                self.base.remove(&key);
            }
            self.settle(Part::Square(key));
            report.written.push(label_of(key));
        }
        if zones {
            let text = self.zones.write();
            write_whole(&self.zones_path(), &text)?;
            self.zones_base = (Some(text), self.zones.clone());
            self.settle(Part::Zones);
            report.written.push(ZONES.into());
        }
        Ok(())
    }

    fn back_up_disk(&self, squares: &[Key], zones: bool) -> Result<String, String> {
        let dir = self
            .recovery_dir
            .as_deref()
            .ok_or("no recovery folder to back up into")?;
        let backup = timestamped(dir, "disk")?;
        let mut files: Vec<String> = squares.iter().map(|&k| label_of(k)).collect();
        if zones {
            files.push(ZONES.into());
        }
        for file in files {
            if let Some(text) = read_if_there(&self.root.join(&file))? {
                write_whole(&backup.join(&file), &text)?;
            }
        }
        Ok(backup.display().to_string())
    }

    /// Take the disk's version of these squares, and of the zones if they changed there. The document's own versions
    /// of what differs are copied to the recovery folder first. Clears undo.
    pub fn reload_from_disk(&mut self, keys: &[Key]) -> Result<Delta, String> {
        self.take_disk(keys, false)
    }

    /// Give up everything unsaved, zones too. A copy goes to the recovery folder, as with [`Self::reload_from_disk`].
    pub fn discard_changes(&mut self) -> Result<Delta, String> {
        let keys = self.dirty();
        self.take_disk(&keys, self.zones_dirty())
    }

    fn take_disk(&mut self, keys: &[Key], with_zones: bool) -> Result<Delta, String> {
        self.cancel();
        let mut read = Vec::new();
        for &key in keys {
            let path = self.map_path(key);
            let found = if path.exists() {
                Some(read_square(&path)?)
            } else {
                None
            };
            read.push((key, found));
        }
        let zones_text = read_if_there(&self.zones_path())?;
        let unchanged = zones_text == self.zones_base.0 && !self.is_stale(Part::Zones);
        let zones = if unchanged && !with_zones {
            None
        } else {
            let doc = zones_text.as_deref().map(ZoneDoc::parse).transpose()?;
            Some(doc.unwrap_or_default())
        };
        let backup = self.back_up_document(keys, zones.is_some())?;

        let mut done = Vec::new();
        for (key, found) in read {
            if let Some(square) = self.squares.get(&key) {
                let square = Box::new(square.clone());
                self.act(Change::Delete { at: key, square }, &mut done);
            }
            self.base.remove(&key);
            self.odd.remove(&key);
            self.settle(Part::Square(key));
            if let Some((text, map)) = found {
                let square = self.adopt(map.clone(), FileStyle::of(&text));
                if write_square(&map, &square.style) != text {
                    self.odd.insert(key);
                }
                let square = Box::new(square);
                self.act(Change::Create { at: key, square }, &mut done);
                self.base.insert(key, Base { text, map });
            }
        }
        if let Some(after) = zones {
            self.zones_base = (zones_text, after.clone());
            self.settle(Part::Zones);
            let before = Box::new(self.zones.clone());
            let after = Box::new(after);
            self.act(Change::Zones { before, after }, &mut done);
        }
        self.undo.clear();
        self.redo.clear();
        self.committed();
        let mut delta = Delta::of(&done);
        delta.backup = backup;
        Ok(delta)
    }

    pub(super) fn back_up_document(&self, keys: &[Key], zones: bool) -> Result<String, String> {
        let dirty: Vec<Key> = self
            .dirty()
            .into_iter()
            .filter(|k| keys.contains(k) && self.squares.contains_key(k))
            .collect();
        let zones = zones && self.zones_dirty();
        let Some(dir) = self.recovery_dir.as_deref() else {
            return Ok(String::new());
        };
        if dirty.is_empty() && !zones {
            return Ok(String::new());
        }
        let backup = timestamped(dir, "editor")?;
        for key in dirty {
            if let Some(text) = self.render(key) {
                write_whole(&backup.join(label_of(key)), &text)?;
            }
        }
        if zones {
            write_whole(&backup.join(ZONES), &self.zones.write())?;
        }
        Ok(backup.display().to_string())
    }
}
