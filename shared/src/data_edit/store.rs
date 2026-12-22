//! The data document and the disk.

use super::{DataDocument, Problem};
use crate::content::{Content, IdLock, LOCK_FILE, TYPINGS_FILE, definitions, load_texts};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveReport {
    pub ok: bool,
    pub error: String,
    pub written: Vec<String>,
    /// Files changed on disk since they were read: nothing was written.
    pub conflicts: Vec<String>,
    /// What stops the server from starting: nothing was written.
    pub problems: Vec<Problem>,
    /// Keys that got an id.
    pub new_ids: Vec<String>,
    /// Keys whose id was put away for good.
    pub retired: Vec<String>,
}

pub(super) fn read_if_there(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        // As git keeps them; a checkout may have changed the line ends.
        Ok(text) => Ok(Some(text.replace("\r\n", "\n"))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Through a temporary file, so that a crash leaves either the old file or the new.
pub(super) fn write_whole(path: &Path, text: &str) -> Result<(), String> {
    let temporary = path.with_extension("tmp");
    let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
    folder
        .and_then(|()| fs::write(&temporary, text))
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|e| {
            let _ = fs::remove_file(&temporary);
            format!("cannot write {}: {e}", path.display())
        })
}

/// Every file with this extension under `root/folder`, as (label, text), in order.
pub(super) fn read_folder(
    root: &Path,
    folder: &str,
    extension: &str,
) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let path = root.join(folder);
    let entries = match fs::read_dir(&path) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let label = format!("{folder}/{}", entry.file_name().to_string_lossy());
        let path = entry.path();
        if path.is_dir() {
            out.extend(read_folder(root, &label, extension)?);
        } else if path.extension().is_some_and(|e| e == extension)
            && let Some(text) = read_if_there(&path)?
        {
            out.push((label, text));
        }
    }
    out.sort();
    Ok(out)
}

/// `data/<folders>/<name>.toml` in plain names, so that nothing outside the folder can be written.
pub(super) fn is_good_label(file: &str) -> bool {
    let Some(rest) = file
        .strip_prefix("data/")
        .and_then(|f| f.strip_suffix(".toml"))
    else {
        return false;
    };
    rest.split('/').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    })
}

impl DataDocument {
    pub(super) fn lock(&self) -> Result<IdLock, String> {
        let text = read_if_there(&self.root.join(LOCK_FILE))?;
        let text = text.ok_or_else(|| format!("there is no {LOCK_FILE}"))?;
        IdLock::parse(&text).map_err(|errors| format!("{LOCK_FILE}: {}", errors.join("; ")))
    }

    /// Edited files that someone else has changed on disk since.
    pub fn conflicts(&self) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in self.dirty() {
            let disk = read_if_there(&self.root.join(&file))?;
            let known = self.files.get(&file).and_then(|f| f.disk.as_ref());
            if disk.as_ref() != known || self.stale.contains(&file) {
                out.push(file);
            }
        }
        Ok(out)
    }

    /// Read again what changed on disk and is not edited here. Answers those files. Steps on them can no longer be
    /// undone, so undo starts afresh if there were any.
    pub fn refresh(&mut self) -> Result<Vec<String>, String> {
        let dirty: BTreeSet<String> = self.dirty().into_iter().collect();
        let mut on_disk = read_folder(&self.root, "data", "toml")?;
        let there: BTreeSet<String> = on_disk.iter().map(|(file, _)| file.clone()).collect();
        let mut gone: Vec<String> = self
            .files
            .iter()
            .filter(|(file, held)| {
                super::is_data(file) && held.disk.is_some() && !there.contains(*file)
            })
            .map(|(file, _)| file.clone())
            .collect();
        on_disk.retain(|(file, text)| {
            self.files.get(file).and_then(|f| f.disk.as_ref()) != Some(text)
        });
        for file in &self.shown {
            let now = read_if_there(&self.root.join(file))?;
            let known = self.files.get(file).and_then(|f| f.disk.as_ref());
            match now {
                Some(text) if Some(&text) != known => on_disk.push((file.clone(), text)),
                None if known.is_some() => gone.push(file.clone()),
                _ => {}
            }
        }
        let changed = on_disk
            .into_iter()
            .map(|(file, text)| (file, Some(text)))
            .chain(gone.into_iter().map(|file| (file, None)));
        let mut out = Vec::new();
        for (file, text) in changed.filter(|(file, _)| !dirty.contains(file)) {
            self.put(&file, text.clone());
            if let Some(held) = self.files.get_mut(&file) {
                held.disk = text;
            }
            out.push(file);
        }
        let stepped = |edits: &[super::Edit]| {
            let mut changes = edits.iter().flat_map(|e| &e.changes);
            changes.any(|c| out.contains(&c.file))
        };
        if stepped(&self.undo) || stepped(&self.redo) {
            self.undo.clear();
            self.redo.clear();
        }
        Ok(out)
    }

    /// Give up the edits of a file for what is on disk.
    pub fn take_disk(&mut self, file: &str) -> Result<(), String> {
        let disk = read_if_there(&self.root.join(file))?;
        self.put(file, disk.clone());
        if let Some(held) = self.files.get_mut(file) {
            held.disk = disk;
        }
        self.stale.remove(file);
        self.undo.clear();
        self.redo.clear();
        self.write_journal();
        Ok(())
    }

    /// Write what changed, the ids of what is new, renamed or gone, and the script typings. All or, short of a failing
    /// disk, nothing: content the server would refuse is not written, nor anything over a file changed by someone else.
    pub fn save(&mut self) -> SaveReport {
        match self.try_save() {
            Ok(report) => report,
            Err(error) => SaveReport {
                error,
                ..SaveReport::default()
            },
        }
    }

    fn try_save(&mut self) -> Result<SaveReport, String> {
        let mut report = SaveReport {
            conflicts: self.conflicts()?,
            ..SaveReport::default()
        };
        if !report.conflicts.is_empty() {
            report.error = "changed on disk since".into();
            return Ok(report);
        }
        // What others changed counts in the check too.
        self.refresh()?;
        let defs = match load_texts(&self.texts()) {
            Ok(defs) => defs,
            Err(errors) => {
                report.error = "the server would not start with this".into();
                report.problems = errors.into_iter().map(Problem::from).collect();
                return Ok(report);
            }
        };
        let mut lock = self.lock()?;
        let before = lock.to_text();
        for key in &self.parked {
            if defs.contains(key) {
                lock.restore(key);
            }
        }
        for key in lock.undefined(&defs) {
            let mut now = &key;
            for (old, new) in &self.renamed {
                if now == old {
                    now = new;
                }
            }
            if now == &key || lock.rename(&defs, &key, now).is_err() {
                lock.retire(&defs, &key)?;
                report.retired.push(key);
            }
        }
        let new = lock.assign(&defs).map_err(|e| e.join("; "))?;
        report.new_ids = new.into_iter().map(|(key, _)| key).collect();

        let content = Content { defs, ids: lock };
        content.check().map_err(|errors| {
            let all: Vec<String> = errors.iter().map(ToString::to_string).collect();
            all.join("; ")
        })?;
        for file in self.dirty() {
            let path = self.root.join(&file);
            let text = self.files.get(&file).and_then(|f| f.text.clone());
            match &text {
                Some(text) => write_whole(&path, text)?,
                None => fs::remove_file(&path).map_err(|e| format!("cannot remove {file}: {e}"))?,
            }
            if let Some(held) = self.files.get_mut(&file) {
                held.disk = text;
            }
            report.written.push(file);
        }
        let lock_text = content.ids.to_text();
        if lock_text != before {
            write_whole(&self.root.join(LOCK_FILE), &lock_text)?;
            report.written.push(LOCK_FILE.into());
        }
        let typings = self.root.join(TYPINGS_FILE);
        if let Some(old) = read_if_there(&typings)? {
            let text = definitions(&content);
            if text != old {
                write_whole(&typings, &text)?;
                report.written.push(TYPINGS_FILE.into());
            }
        }
        self.parked.extend(report.retired.iter().cloned());
        self.renamed.clear();
        self.stale.clear();
        if let Some(last) = self.undo.last_mut() {
            last.open = None;
        }
        self.let_go();
        self.write_journal();
        report.ok = true;
        Ok(report)
    }
}
