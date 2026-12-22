//! The data document and the disk.

use super::{DataDocument, Problem};
use crate::content::{Content, IdLock, LOCK_FILE, TYPINGS_FILE, definitions, load_texts};
use crate::edited::{read_folder, read_if_there, write_whole};
use std::collections::BTreeSet;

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
        let text = read_if_there(&self.held.root.join(LOCK_FILE))?;
        let text = text.ok_or_else(|| format!("there is no {LOCK_FILE}"))?;
        IdLock::parse(&text).map_err(|errors| format!("{LOCK_FILE}: {}", errors.join("; ")))
    }

    /// Edited files that someone else has changed on disk since.
    pub fn conflicts(&self) -> Result<Vec<String>, String> {
        self.held.conflicts()
    }

    /// Read again what changed on disk and is not edited here. Answers those files. Steps on them can no longer be
    /// undone, so undo starts afresh if there were any.
    pub fn refresh(&mut self) -> Result<Vec<String>, String> {
        let root = &self.held.root;
        let on_disk = read_folder(root, "data", "toml")?;
        let there: BTreeSet<&String> = on_disk.iter().map(|(file, _)| file).collect();
        let gone: Vec<String> = self
            .held
            .files
            .keys()
            .filter(|file| super::is_data(file) && !there.contains(file))
            .cloned()
            .collect();
        let mut now: Vec<(String, Option<String>)> = Vec::new();
        for file in &self.shown {
            now.push((file.clone(), read_if_there(&root.join(file))?));
        }
        now.extend(gone.into_iter().map(|file| (file, None)));
        now.extend(on_disk.into_iter().map(|(file, text)| (file, Some(text))));
        let changed = self.held.refresh(now);
        self.parse_all(&changed);
        Ok(changed)
    }

    /// Give up the edits of a file for what is on disk.
    pub fn take_disk(&mut self, file: &str) -> Result<(), String> {
        self.held.take_disk(file)?;
        self.parse(file);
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
            for (old, new) in &self.held.renamed {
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
        report.written = self.held.write()?;
        let lock_text = content.ids.to_text();
        if lock_text != before {
            write_whole(&self.held.root.join(LOCK_FILE), &lock_text)?;
            report.written.push(LOCK_FILE.into());
        }
        let typings = self.held.root.join(TYPINGS_FILE);
        if let Some(old) = read_if_there(&typings)? {
            let text = definitions(&content);
            if text != old {
                write_whole(&typings, &text)?;
                report.written.push(TYPINGS_FILE.into());
            }
        }
        self.parked.extend(report.retired.iter().cloned());
        self.let_go();
        self.held.saved();
        report.ok = true;
        Ok(report)
    }
}
