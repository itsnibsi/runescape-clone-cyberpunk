//! The crash-recovery journal (`docs/design/map-editor.md`, "Recovery"): what saving would write, kept in the recovery
//! folder after every step.
//!
//! A journal is a folder of files named for their contents, and a manifest that names and hashes them. The manifest is
//! written last, so a crash leaves the earlier journal or the new one, and anything damaged reads as no journal.

use super::change::{Change, Delta};
use super::save::write_whole;
use super::{Document, FileStyle, Key, Square, ZoneDoc};
use crate::map::{MapSquare, file_name_of};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MANIFEST: &str = "manifest.toml";

/// One file the journal can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Part {
    Square(Key),
    Zones,
}

/// A file as journaled.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    /// The journal's file and the hash of its text, or none if saving would remove the file.
    file: Option<(String, u64)>,
    /// The hash of what was read from disk, or none if there was no file.
    base: Option<u64>,
}

#[derive(Debug, Default)]
pub(super) struct Journal {
    /// This content folder's journal inside the recovery folder.
    folder: Option<PathBuf>,
    /// What the folder holds, as written by this document.
    entries: BTreeMap<Part, Entry>,
    /// Parts changed since the journal was last written.
    unwritten: BTreeSet<Part>,
    /// A journal found on disk that the author has not answered for: `folder`, or where it was moved aside to.
    offer: Option<PathBuf>,
    /// Recovered parts whose disk file had moved on: the hash of what they were based on. Saving them conflicts.
    stale: BTreeMap<Part, Option<u64>>,
    error: Option<String>,
}

/// What a journal left behind holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovery {
    /// When it was written, in milliseconds since 1970.
    pub when: u64,
    pub squares: Vec<Key>,
    pub zones: bool,
    /// A file it would replace has changed on disk since.
    pub stale: bool,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    when: u64,
    #[serde(default)]
    file: Vec<Listed>,
}

#[derive(Serialize, Deserialize)]
struct Listed {
    /// Absent for the zones file.
    #[serde(skip_serializing_if = "Option::is_none")]
    square: Option<(i32, i32, i16)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// Hashes are in hex: TOML's integers are signed.
    #[serde(skip_serializing_if = "Option::is_none")]
    hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    base: Option<String>,
}

/// A journal read back whole.
struct Found {
    when: u64,
    parts: BTreeMap<Part, Entry>,
    texts: BTreeMap<Part, String>,
}

/// FNV-1a: the same in every build, unlike the standard hasher.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn hex(of: u64) -> String {
    format!("{of:016x}")
}

fn millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The journal in `folder`, or `None` unless every file it names is there as it was written.
fn read(folder: &Path) -> Option<Found> {
    let text = fs::read_to_string(folder.join(MANIFEST)).ok()?;
    let manifest: Manifest = toml::from_str(&text).ok()?;
    if manifest.version != 1 || manifest.file.is_empty() {
        return None;
    }
    let unhex = |of: &str| u64::from_str_radix(of, 16).ok();
    let mut found = Found {
        when: manifest.when,
        parts: BTreeMap::new(),
        texts: BTreeMap::new(),
    };
    for listed in manifest.file {
        let part = listed.square.map_or(Part::Zones, Part::Square);
        let file = match (listed.name, listed.hash) {
            (Some(name), Some(wanted)) => {
                // A plain file name: nothing outside the journal is read.
                if Path::new(&name).file_name() != Some(name.as_ref()) {
                    return None;
                }
                let text = fs::read_to_string(folder.join(&name)).ok()?;
                let wanted = unhex(&wanted)?;
                if hash(&text) != wanted {
                    return None;
                }
                found.texts.insert(part, text);
                Some((name, wanted))
            }
            (None, None) => None,
            _ => return None,
        };
        let base = match listed.base {
            Some(base) => Some(unhex(&base)?),
            None => None,
        };
        found.parts.insert(part, Entry { file, base });
    }
    Some(found)
}

/// Delete a journal folder: the manifest first, so that what is left never reads as a journal.
fn remove(folder: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("cannot remove {}: {e}", folder.display());
    let gone = |result: std::io::Result<()>| match result {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(failed(e)),
        _ => Ok(()),
    };
    gone(fs::remove_file(folder.join(MANIFEST)))?;
    match fs::read_dir(folder) {
        Ok(entries) => {
            for entry in entries {
                gone(fs::remove_file(entry.map_err(failed)?.path()))?;
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(failed(e)),
    }
    gone(fs::remove_dir(folder))
}

impl Document {
    /// Where the journal and the backups go. A journal already there is kept until it is recovered or discarded.
    pub fn set_recovery_dir(&mut self, dir: &Path) {
        self.recovery_dir = Some(dir.to_path_buf());
        // One journal for each content folder, so that a test copy never takes the real one's place.
        let root: PathBuf = self.root.components().collect();
        let folder = dir.join(format!("journal-{}", hex(hash(&root.to_string_lossy()))));
        if self.journal.folder.as_ref() == Some(&folder) {
            return;
        }
        let left = fs::read_dir(&folder).is_ok_and(|mut entries| entries.next().is_some());
        self.journal.offer = left.then(|| folder.clone());
        self.journal.folder = Some(folder);
        self.journal.entries.clear();
    }

    /// Why the journal could not be written or removed, once.
    pub fn take_journal_error(&mut self) -> Option<String> {
        self.journal.error.take()
    }

    /// Whether a recovered part still has to conflict with disk.
    pub(super) fn is_stale(&self, part: Part) -> bool {
        self.journal.stale.contains_key(&part)
    }

    /// The disk's version of this part has been taken or written over.
    pub(super) fn settle(&mut self, part: Part) {
        self.journal.stale.remove(&part);
        self.journal.unwritten.insert(part);
    }

    /// Have the next write of the journal look at this part.
    pub(super) fn journal_later(&mut self, part: Part) {
        self.journal.unwritten.insert(part);
    }

    /// Have the next write of the journal look at all it holds, the disk having changed.
    pub(super) fn journal_all_later(&mut self) {
        let held: Vec<Part> = self.journal.entries.keys().copied().collect();
        self.journal.unwritten.extend(held);
    }

    /// The hash of what was read for this part.
    fn read_hash(&self, part: Part) -> Option<u64> {
        match part {
            Part::Square(key) => self.base.get(&key).map(|b| hash(&b.text)),
            Part::Zones => self.zones_base.0.as_deref().map(hash),
        }
    }

    /// What saving would do to this part: nothing, remove its file, or write this text.
    fn pending(&self, part: Part) -> Option<Option<String>> {
        match part {
            Part::Square(key) => {
                let now = self.squares.get(&key).map(|s| &s.map);
                (now != self.base.get(&key).map(|b| &b.map)).then(|| self.render(key))
            }
            Part::Zones => self.zones_dirty().then(|| Some(self.zones.write())),
        }
    }

    /// A step has been made, undone or redone. A failure is kept for [`Self::take_journal_error`].
    pub(super) fn committed(&mut self) {
        if let Err(error) = self.write_journal() {
            self.journal.error = Some(error);
        }
    }

    fn write_journal(&mut self) -> Result<(), String> {
        let Some(folder) = self.journal.folder.clone() else {
            return Ok(());
        };
        let mut next = self.journal.entries.clone();
        let mut fresh: Vec<(String, String)> = Vec::new();
        for &part in &self.journal.unwritten {
            let Some(saved) = self.pending(part) else {
                next.remove(&part);
                continue;
            };
            let file = saved.map(|text| {
                let of = hash(&text);
                let stem = match part {
                    Part::Square((x, y, level)) => file_name_of(x, y, level)
                        .trim_end_matches(".toml")
                        .to_string(),
                    Part::Zones => "zones".to_string(),
                };
                let name = format!("{stem}-{}.toml", hex(of));
                let held = self
                    .journal
                    .entries
                    .get(&part)
                    .and_then(|e| e.file.as_ref());
                if held.is_none_or(|(held, _)| *held != name) {
                    fresh.push((name.clone(), text));
                }
                (name, of)
            });
            let base = self.journal.stale.get(&part).copied();
            let base = base.unwrap_or_else(|| self.read_hash(part));
            next.insert(part, Entry { file, base });
        }
        if next == self.journal.entries {
            self.journal.unwritten.clear();
            return Ok(());
        }
        if next.is_empty() {
            remove(&folder)?;
        } else {
            self.move_offer_aside(&folder)?;
            fs::create_dir_all(&folder)
                .map_err(|e| format!("cannot make {}: {e}", folder.display()))?;
            for (name, text) in &fresh {
                write_whole(&folder.join(name), text)?;
            }
            let manifest = Manifest {
                version: 1,
                when: millis(),
                file: next
                    .iter()
                    .map(|(part, entry)| Listed {
                        square: match part {
                            Part::Square(key) => Some(*key),
                            Part::Zones => None,
                        },
                        name: entry.file.as_ref().map(|(name, _)| name.clone()),
                        hash: entry.file.as_ref().map(|&(_, of)| hex(of)),
                        base: entry.base.map(hex),
                    })
                    .collect(),
            };
            let manifest = toml::to_string(&manifest)
                .map_err(|e| format!("cannot write the journal's manifest: {e}"))?;
            write_whole(&folder.join(MANIFEST), &manifest)?;
            // What the manifest no longer names. Left behind, it does no harm.
            for (part, old) in &self.journal.entries {
                let kept = next.get(part).and_then(|e| e.file.as_ref());
                if let Some((name, _)) = &old.file
                    && kept.is_none_or(|(kept, _)| kept != name)
                {
                    let _ = fs::remove_file(folder.join(name));
                }
            }
        }
        self.journal.entries = next;
        self.journal.unwritten.clear();
        Ok(())
    }

    /// Before writing over a journal nobody has answered for, keep it under its own name.
    fn move_offer_aside(&mut self, folder: &Path) -> Result<(), String> {
        if self.journal.offer.as_deref() != Some(folder) {
            return Ok(());
        }
        let parent = folder.parent().unwrap_or(folder);
        let now = millis();
        let mut aside = parent.join(format!("unanswered-{now}"));
        let mut n = 1;
        while aside.exists() {
            n += 1;
            aside = parent.join(format!("unanswered-{now}-{n}"));
        }
        fs::rename(folder, &aside)
            .map_err(|e| format!("cannot keep the earlier journal {}: {e}", folder.display()))?;
        self.journal.offer = Some(aside);
        Ok(())
    }

    /// What was left unsaved by an earlier document, if it can be read whole and differs from the disk.
    pub fn recovery(&self) -> Option<Recovery> {
        let found = read(self.journal.offer.as_deref()?)?;
        let mut out = Recovery {
            when: found.when,
            squares: Vec::new(),
            zones: false,
            stale: false,
        };
        for (&part, entry) in &found.parts {
            let disk = self.read_hash(part);
            if entry.file.as_ref().map(|&(_, of)| of) == disk {
                continue;
            }
            out.stale |= entry.base != disk;
            match part {
                Part::Square(key) => out.squares.push(key),
                Part::Zones => out.zones = true,
            }
        }
        (out.zones || !out.squares.is_empty()).then_some(out)
    }

    /// Put the journal's contents into the document, unsaved. Unsaved work on the same files is copied to the recovery
    /// folder first. Clears undo. Where the disk has changed since, saving conflicts.
    pub fn recover(&mut self) -> Result<Delta, String> {
        self.cancel();
        let offer = self.journal.offer.clone();
        let (offer, found) = offer
            .and_then(|o| read(&o).map(|found| (o, found)))
            .ok_or("there is nothing to recover")?;

        // Read everything before changing anything.
        let mut squares: Vec<(Key, Option<(MapSquare, FileStyle)>)> = Vec::new();
        let mut zones = None;
        for (&part, entry) in &found.parts {
            let text = found.texts.get(&part);
            match part {
                Part::Square(key) => {
                    let map = match (text, &entry.file) {
                        (Some(text), Some((name, _))) => {
                            let file = file_name_of(key.0, key.1, key.2);
                            let map = crate::map::parse(&file, text)
                                .map_err(|e| format!("{name}: {e}"))?;
                            if (map.square.0, map.square.1, map.level) != key {
                                return Err(format!("{name} is of another square"));
                            }
                            Some((map, FileStyle::of(text)))
                        }
                        _ => None,
                    };
                    squares.push((key, map));
                }
                Part::Zones => {
                    zones = Some(match text {
                        Some(text) => ZoneDoc::parse(text)?,
                        None => ZoneDoc::default(),
                    });
                }
            }
        }
        let keys: Vec<Key> = squares.iter().map(|(key, _)| *key).collect();
        let backup = self.back_up_document(&keys, zones.is_some())?;

        let mut done = Vec::new();
        for (key, map) in squares {
            let now = self.squares.get(&key);
            if now.map(|s| (&s.map, &s.style)) == map.as_ref().map(|(m, s)| (m, s)) {
                continue;
            }
            if let Some(square) = now {
                let square: Box<Square> = Box::new(square.clone());
                self.act(Change::Delete { at: key, square }, &mut done);
            }
            if let Some((map, style)) = map {
                let square = Box::new(self.adopt(map, style));
                self.act(Change::Create { at: key, square }, &mut done);
            }
        }
        if let Some(after) = zones
            && after != self.zones
        {
            let before = Box::new(self.zones.clone());
            let after = Box::new(after);
            self.act(Change::Zones { before, after }, &mut done);
        }
        for (&part, entry) in &found.parts {
            if self.pending(part).is_some() && entry.base != self.read_hash(part) {
                self.journal.stale.insert(part, entry.base);
            }
            self.journal.unwritten.insert(part);
        }
        self.undo.clear();
        self.redo.clear();

        // Answered. If it is still in place, this document's journal takes it over.
        self.journal.offer = None;
        let in_place = self.journal.folder.as_ref() == Some(&offer);
        if in_place {
            self.journal.entries = found.parts;
        }
        if let Err(error) = self.write_journal() {
            self.journal.error = Some(error);
        } else if !in_place && let Err(error) = remove(&offer) {
            self.journal.error = Some(error);
        }
        let mut delta = Delta::of(&done);
        delta.backup = backup;
        Ok(delta)
    }

    /// Delete the journal that was offered.
    pub fn discard_recovery(&mut self) {
        if let Some(offer) = self.journal.offer.take()
            && let Err(error) = remove(&offer)
        {
            self.journal.error = Some(error);
        }
    }
}
