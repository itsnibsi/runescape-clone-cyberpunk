//! Text files of the content folder while an editor works on them: undo, a journal for after a crash, and no writing over
//! what someone else changed. What the texts mean is the business of the documents (`data_edit`, `ui::edit`).
//!
//! What was not touched keeps its bytes. A step is the texts it changed, before and after, so that undo is exact.

mod recovery;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub use recovery::Recovery;

/// How many steps can be undone.
const MOST_STEPS: usize = 500;

/// A file under the content folder, by its label (`data/items/food.toml`).
pub(crate) struct File {
    /// As last read or written; `None` for one that is new.
    pub disk: Option<String>,
    /// As edited; `None` once nothing is left of it.
    pub text: Option<String>,
}

/// What an edit made of one file.
#[derive(Clone)]
struct Change {
    file: String,
    before: Option<String>,
    after: Option<String>,
}

struct Edit {
    label: String,
    changes: Vec<Change>,
    /// Keys that became others, for the ids.
    renamed: Vec<(String, String)>,
    /// Typing in one field is one step: the field, while more of the same may follow.
    open: Option<String>,
}

/// A step taken back or made again: what it was, and the files that are other now.
pub(crate) struct Stepped {
    pub label: String,
    pub files: Vec<String>,
}

pub(crate) struct EditedFiles {
    pub root: PathBuf,
    pub files: BTreeMap<String, File>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    /// Every renaming since the last save, undone ones as their opposite: what has become of the keys that have ids.
    pub renamed: Vec<(String, String)>,
    /// Files whose recovered text was made from another version than the disk has.
    stale: BTreeSet<String>,
    /// The journal's name starts with it: each kind of document has its own.
    kind: &'static str,
    recovery: Option<PathBuf>,
    offer: Option<recovery::Journal>,
    journal_error: Option<String>,
}

impl EditedFiles {
    pub fn new(root: &Path, kind: &'static str) -> EditedFiles {
        EditedFiles {
            root: root.to_path_buf(),
            files: BTreeMap::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            renamed: Vec::new(),
            stale: BTreeSet::new(),
            kind,
            recovery: None,
            offer: None,
            journal_error: None,
        }
    }

    /// Take a file as it is on disk.
    pub fn hold(&mut self, file: String, disk: Option<String>) {
        let text = disk.clone();
        self.files.insert(file, File { disk, text });
    }

    pub fn text(&self, file: &str) -> Option<&str> {
        self.files.get(file)?.text.as_deref()
    }

    /// Change texts as one step. `open` joins it to the step before if that had the same. Answers the files that changed.
    pub fn commit(
        &mut self,
        label: String,
        texts: Vec<(String, Option<String>)>,
        renamed: Vec<(String, String)>,
        open: Option<String>,
    ) -> Vec<String> {
        let mut changes = Vec::new();
        for (file, after) in texts {
            let before = self.files.get(&file).and_then(|f| f.text.clone());
            if before != after {
                changes.push(Change {
                    file,
                    before,
                    after,
                });
            }
        }
        if changes.is_empty() {
            return Vec::new();
        }
        for change in &changes {
            self.put(&change.file, change.after.clone());
        }
        let files = changes.iter().map(|c| c.file.clone()).collect();
        self.redo.clear();
        self.renamed.extend(renamed.iter().cloned());
        let same = open.is_some() && self.undo.last().is_some_and(|last| last.open == open);
        match self.undo.last_mut().filter(|_| same) {
            Some(last) => {
                for change in changes {
                    match last.changes.iter_mut().find(|c| c.file == change.file) {
                        Some(earlier) => earlier.after = change.after,
                        None => last.changes.push(change),
                    }
                }
            }
            None => self.undo.push(Edit {
                label,
                changes,
                renamed,
                open,
            }),
        }
        if self.undo.len() > MOST_STEPS {
            self.undo.remove(0);
        }
        self.write_journal();
        files
    }

    fn put(&mut self, file: &str, text: Option<String>) {
        if let Some(held) = self.files.get_mut(file) {
            held.text = text;
        } else {
            let disk = read_if_there(&self.root.join(file)).ok().flatten();
            self.files.insert(file.to_string(), File { disk, text });
        }
    }

    /// Whether every file is still as a step left it: maps and scripts are edited elsewhere too.
    fn stands(&self, wanted: impl Iterator<Item = (String, Option<String>)>) -> Result<(), String> {
        for (file, text) in wanted {
            let now = match self.files.get(&file) {
                Some(held) => held.text.clone(),
                None => read_if_there(&self.root.join(&file))?,
            };
            if now != text {
                return Err(format!("{file} has changed since"));
            }
        }
        Ok(())
    }

    /// Take the last step back and answer what it was, if there is one.
    pub fn undo(&mut self) -> Result<Option<Stepped>, String> {
        let Some(edit) = self.undo.pop() else {
            return Ok(None);
        };
        let left = edit.changes.iter();
        if let Err(why) = self.stands(left.map(|c| (c.file.clone(), c.after.clone()))) {
            self.undo.push(edit);
            return Err(why);
        }
        for change in edit.changes.iter().rev() {
            self.put(&change.file, change.before.clone());
        }
        let back = edit.renamed.iter().rev();
        self.renamed
            .extend(back.map(|(old, new)| (new.clone(), old.clone())));
        let stepped = edit.stepped();
        self.redo.push(edit);
        self.write_journal();
        Ok(Some(stepped))
    }

    pub fn redo(&mut self) -> Result<Option<Stepped>, String> {
        let Some(edit) = self.redo.pop() else {
            return Ok(None);
        };
        let left = edit.changes.iter();
        if let Err(why) = self.stands(left.map(|c| (c.file.clone(), c.before.clone()))) {
            self.redo.push(edit);
            return Err(why);
        }
        for change in &edit.changes {
            self.put(&change.file, change.after.clone());
        }
        self.renamed.extend(edit.renamed.iter().cloned());
        let stepped = edit.stepped();
        self.undo.push(Edit { open: None, ..edit });
        self.write_journal();
        Ok(Some(stepped))
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|e| e.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|e| e.label.as_str())
    }

    /// The files that saving would write.
    pub fn dirty(&self) -> Vec<String> {
        let changed = self.files.iter().filter(|(_, f)| f.disk != f.text);
        changed.map(|(file, _)| file.clone()).collect()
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

    /// Take what the disk has now (`None`: it is gone) for each file that differs and is not edited here. Answers those.
    /// Steps on them can no longer be undone, so undo starts afresh if there were any.
    pub fn refresh(&mut self, on_disk: Vec<(String, Option<String>)>) -> Vec<String> {
        let dirty: BTreeSet<String> = self.dirty().into_iter().collect();
        let mut out = Vec::new();
        for (file, text) in on_disk {
            let known = self.files.get(&file).and_then(|f| f.disk.as_ref());
            if dirty.contains(&file) || known == text.as_ref() {
                continue;
            }
            self.hold(file.clone(), text);
            out.push(file);
        }
        let stepped = |edits: &[Edit]| {
            let mut changes = edits.iter().flat_map(|e| &e.changes);
            changes.any(|c| out.contains(&c.file))
        };
        if stepped(&self.undo) || stepped(&self.redo) {
            self.undo.clear();
            self.redo.clear();
        }
        out
    }

    /// Give up the edits of a file for what is on disk.
    pub fn take_disk(&mut self, file: &str) -> Result<(), String> {
        let disk = read_if_there(&self.root.join(file))?;
        self.hold(file.to_string(), disk);
        self.stale.remove(file);
        self.undo.clear();
        self.redo.clear();
        self.write_journal();
        Ok(())
    }

    /// Write every edited file and answer which. The caller has checked them, and that nobody else changed them.
    pub fn write(&mut self) -> Result<Vec<String>, String> {
        let mut written = Vec::new();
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
            written.push(file);
        }
        Ok(written)
    }

    /// All is written: what was for the time until then is done with.
    pub fn saved(&mut self) {
        self.renamed.clear();
        self.stale.clear();
        if let Some(last) = self.undo.last_mut() {
            last.open = None;
        }
        self.write_journal();
    }
}

impl Edit {
    fn stepped(&self) -> Stepped {
        Stepped {
            label: self.label.clone(),
            files: self.changes.iter().map(|c| c.file.clone()).collect(),
        }
    }
}

pub(crate) fn read_if_there(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        // As git keeps them; a checkout may have changed the line ends.
        Ok(text) => Ok(Some(text.replace("\r\n", "\n"))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

/// Through a temporary file, so that a crash leaves either the old file or the new.
pub(crate) fn write_whole(path: &Path, text: &str) -> Result<(), String> {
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
pub(crate) fn read_folder(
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
