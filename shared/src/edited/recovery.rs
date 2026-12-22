//! Unsaved work, kept in one file of the recovery folder after every step, for after a crash.

use super::{Change, Edit, EditedFiles, read_if_there, write_whole};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Journal {
    version: u32,
    when: u64,
    #[serde(default)]
    renamed: Vec<(String, String)>,
    #[serde(default)]
    file: Vec<Kept>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Kept {
    name: String,
    /// What it was edited from; none for a new file.
    #[serde(skip_serializing_if = "Option::is_none")]
    disk: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

/// What an earlier run left unsaved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovery {
    /// Milliseconds since 1970.
    pub when: u64,
    pub files: Vec<String>,
    /// One of them has changed on disk since.
    pub stale: bool,
}

fn name_of(kind: &str, root: &Path) -> String {
    let root: std::path::PathBuf = root.components().collect();
    // FNV-1a, the same in every build: one journal for each content folder.
    let hash = root
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{kind}-{hash:016x}.toml")
}

impl EditedFiles {
    /// Where unsaved work is kept. What is there already is offered (`recovery`) and stays until it is answered for.
    pub fn set_recovery_dir(&mut self, dir: &Path) {
        let file = dir.join(name_of(self.kind, &self.root));
        let left = read_if_there(&file).ok().flatten();
        self.offer = left
            .and_then(|text| toml::from_str::<Journal>(&text).ok())
            .filter(|journal| journal.version == 1);
        self.recovery = Some(file);
    }

    /// Why unsaved work could not be kept, once.
    pub fn take_journal_error(&mut self) -> Option<String> {
        self.journal_error.take()
    }

    pub(super) fn write_journal(&mut self) {
        let Some(path) = self.recovery.clone().filter(|_| self.offer.is_none()) else {
            return;
        };
        let file: Vec<Kept> = self
            .dirty()
            .into_iter()
            .filter_map(|name| {
                let held = self.files.get(&name)?;
                Some(Kept {
                    disk: held.disk.clone(),
                    text: held.text.clone(),
                    name,
                })
            })
            .collect();
        let done = if file.is_empty() {
            match fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            }
        } else {
            let journal = Journal {
                version: 1,
                when: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)),
                renamed: self.renamed.clone(),
                file,
            };
            toml::to_string(&journal)
                .map_err(|e| e.to_string())
                .and_then(|text| write_whole(&path, &text))
        };
        self.journal_error = done.err();
    }

    /// What there is to recover: only files that differ from the disk's.
    pub fn recovery(&self) -> Option<Recovery> {
        let journal = self.offer.as_ref()?;
        let mut out = Recovery {
            when: journal.when,
            files: Vec::new(),
            stale: false,
        };
        for kept in &journal.file {
            let disk = read_if_there(&self.root.join(&kept.name)).ok().flatten();
            if disk != kept.text {
                out.stale |= disk != kept.disk;
                out.files.push(kept.name.clone());
            }
        }
        (!out.files.is_empty()).then_some(out)
    }

    /// Take the unsaved work back, as one step that can be undone. Where the disk has changed since, saving conflicts.
    /// Answers the files it is in.
    pub fn recover(&mut self) -> Result<Vec<String>, String> {
        let journal = self.offer.take().ok_or("there is nothing to recover")?;
        let mut changes = Vec::new();
        for kept in journal.file {
            let plain = Path::new(&kept.name)
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
            if !plain {
                return Err(format!("{} is outside the content folder", kept.name));
            }
            let disk = read_if_there(&self.root.join(&kept.name))?;
            if disk != kept.disk {
                self.stale.insert(kept.name.clone());
            }
            self.put(&kept.name, kept.text.clone());
            if let Some(held) = self.files.get_mut(&kept.name) {
                held.disk.clone_from(&disk);
            }
            changes.push(Change {
                file: kept.name,
                before: disk,
                after: kept.text,
            });
        }
        let files = changes.iter().map(|c| c.file.clone()).collect();
        self.renamed.extend(journal.renamed.iter().cloned());
        self.undo.push(Edit {
            label: "Recover unsaved work".into(),
            changes,
            renamed: journal.renamed,
            open: None,
        });
        self.write_journal();
        Ok(files)
    }

    pub fn discard_recovery(&mut self) {
        self.offer = None;
        self.write_journal();
    }
}
