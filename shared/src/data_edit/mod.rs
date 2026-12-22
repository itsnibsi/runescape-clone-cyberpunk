//! The data editor's document (`docs/design/data-editor.md`): every file under `content/data`, edited in place with undo,
//! checked as the server would, and saved together with the ids and the script typings that follow from it.
//!
//! What was not touched keeps its bytes. A step is the texts it changed, before and after, so that undo is exact.

mod recovery;
mod store;
#[cfg(test)]
mod tests;
mod toml_ops;
mod uses;

use crate::content::{ContentError, Kind, load_texts, valid_name};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item};

pub use recovery::Recovery;
pub use store::SaveReport;
pub use toml_edit::{Array, InlineTable, Value};
pub use toml_ops::Step;
pub use uses::Use;

/// How many steps can be undone.
const MOST_STEPS: usize = 500;

/// A file under the content folder, by its label (`data/items/food.toml`).
struct File {
    /// As last read or written; `None` for one that is new.
    disk: Option<String>,
    /// As edited; `None` once nothing is left of it.
    text: Option<String>,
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

/// Something wrong, or worth a look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub error: bool,
    pub file: String,
    pub line: Option<u32>,
    pub key: Option<String>,
    pub message: String,
}

pub struct DataDocument {
    root: PathBuf,
    files: BTreeMap<String, File>,
    parsed: BTreeMap<String, DocumentMut>,
    /// Key to the file it is in.
    keys: BTreeMap<String, String>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    /// Every renaming since the last save, undone ones as their opposite: what has become of the keys that have ids.
    renamed: Vec<(String, String)>,
    /// Keys whose ids were parked by a save here, so that undoing a removal may take them back.
    parked: BTreeSet<String>,
    /// Files whose recovered text was made from another version than the disk has.
    stale: BTreeSet<String>,
    /// Scripts shown in the editor. They are held from when they were read, so that saving sees what others changed since.
    shown: BTreeSet<String>,
    recovery: Option<PathBuf>,
    offer: Option<recovery::Journal>,
    journal_error: Option<String>,
}

fn is_data(file: &str) -> bool {
    file.starts_with("data/")
}

/// A script the server runs, named plainly: nothing that leads out of the folder.
fn is_script(file: &str) -> bool {
    let name = file
        .strip_prefix("scripts/server/")
        .and_then(|f| f.strip_suffix(".luau"));
    name.is_some_and(|name| {
        let part = |p: &str| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        };
        name.split('/').all(part)
    })
}

/// The keys a parsed file defines, in the order they stand.
fn keys_of(doc: &DocumentMut) -> Vec<String> {
    let mut found = Vec::new();
    for (kind, entries) in doc.iter() {
        if let Some(entries) = entries.as_table_like() {
            found.extend(entries.iter().map(|(name, _)| format!("{kind}.{name}")));
        }
    }
    found
}

/// An item as a value, in the order it is written.
fn plain(item: &Item) -> Option<Value> {
    item.clone().into_value().ok()
}

/// The same without spacing or comments, to compare by.
fn meaning(item: Option<&Item>) -> Option<toml::Value> {
    let value = plain(item?)?.to_string();
    toml::from_str::<toml::Table>(&format!("v = {}", value.trim()))
        .ok()?
        .remove("v")
}

impl DataDocument {
    /// Read `root/data`. A file that is not valid TOML is held as it is, listed as a problem and never written.
    pub fn open(root: &Path) -> Result<DataDocument, String> {
        let mut document = DataDocument {
            root: root.to_path_buf(),
            files: BTreeMap::new(),
            parsed: BTreeMap::new(),
            keys: BTreeMap::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            renamed: Vec::new(),
            parked: BTreeSet::new(),
            stale: BTreeSet::new(),
            shown: BTreeSet::new(),
            recovery: None,
            offer: None,
            journal_error: None,
        };
        for (file, text) in store::read_folder(root, "data", "toml")? {
            document.files.insert(
                file.clone(),
                File {
                    disk: Some(text.clone()),
                    text: Some(text),
                },
            );
            document.parse(&file);
        }
        Ok(document)
    }

    /// Take a file's text as it now is into `parsed` and `keys`.
    fn parse(&mut self, file: &str) {
        self.keys.retain(|_, at| at != file);
        self.parsed.remove(file);
        let text = self.files.get(file).and_then(|f| f.text.as_deref());
        if !is_data(file) {
            return;
        }
        let Some(doc) = text.and_then(|t| t.parse::<DocumentMut>().ok()) else {
            return;
        };
        for key in keys_of(&doc) {
            self.keys.entry(key).or_insert_with(|| file.to_string());
        }
        self.parsed.insert(file.to_string(), doc);
    }

    /// The keys of a kind, in the order of files and of lines.
    pub fn keys(&self, kind: Kind) -> Vec<String> {
        let prefix = format!("{}.", kind.prefix());
        let all = self.parsed.values().flat_map(keys_of);
        all.filter(|key| key.starts_with(&prefix)).collect()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains_key(key)
    }

    pub fn file_of(&self, key: &str) -> Option<&str> {
        self.keys.get(key).map(String::as_str)
    }

    /// The files that hold definitions.
    pub fn files(&self) -> Vec<String> {
        self.parsed.keys().cloned().collect()
    }

    /// What is written for a key; what is left out is not in it.
    pub fn value(&self, key: &str) -> Option<Value> {
        let doc = self.parsed.get(self.keys.get(key)?)?;
        plain(toml_ops::entry(doc, key)?)
    }

    /// The line a definition starts on.
    pub fn line_of(&self, key: &str) -> Option<u32> {
        let text = self.files.get(self.file_of(key)?)?.text.as_deref()?;
        crate::content::header_line(text, key)
    }

    /// Change texts as one step. Nothing changes if any of them would not be TOML.
    fn commit(
        &mut self,
        label: String,
        texts: Vec<(String, Option<String>)>,
        renamed: Vec<(String, String)>,
        open: Option<String>,
    ) -> Result<(), String> {
        let mut changes = Vec::new();
        for (file, after) in texts {
            if let Some(text) = after.as_deref().filter(|_| is_data(&file)) {
                text.parse::<DocumentMut>()
                    .map_err(|e| format!("{file} would be broken: {e}"))?;
            }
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
            return Ok(());
        }
        for change in &changes {
            self.put(&change.file, change.after.clone());
        }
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
        Ok(())
    }

    /// Maps and scripts that are neither changed nor shown need not be watched.
    fn let_go(&mut self) {
        let shown = &self.shown;
        self.files
            .retain(|file, held| is_data(file) || shown.contains(file) || held.disk != held.text);
    }

    /// The text of a server script as edited; `None` if there is none.
    pub fn script(&mut self, file: &str) -> Result<Option<String>, String> {
        if !is_script(file) {
            return Err(format!("{file} is not a server script"));
        }
        self.shown.insert(file.to_string());
        if !self.files.contains_key(file) {
            let disk = store::read_if_there(&self.root.join(file))?;
            let text = disk.clone();
            self.files.insert(file.to_string(), File { disk, text });
        }
        Ok(self.files.get(file).and_then(|f| f.text.clone()))
    }

    /// Write a server script. Typing on in one file is one step.
    pub fn set_script(&mut self, file: &str, text: &str, typing: bool) -> Result<(), String> {
        self.script(file)?;
        let open = typing.then(|| file.to_string());
        let texts = vec![(file.to_string(), Some(text.to_string()))];
        self.commit(format!("Edit {file}"), texts, vec![], open)
    }

    /// The server scripts there are, those not saved yet too.
    pub fn scripts(&self) -> Result<Vec<String>, String> {
        let on_disk = store::read_folder(&self.root, "scripts", "luau")?;
        let mut out: BTreeSet<String> = on_disk.into_iter().map(|(file, _)| file).collect();
        out.extend(
            self.files
                .iter()
                .filter(|(_, f)| f.text.is_some())
                .map(|(n, _)| n.clone()),
        );
        out.retain(|file| is_script(file));
        Ok(out.into_iter().collect())
    }

    fn put(&mut self, file: &str, text: Option<String>) {
        if let Some(held) = self.files.get_mut(file) {
            held.text = text;
        } else {
            let disk = store::read_if_there(&self.root.join(file)).ok().flatten();
            self.files.insert(file.to_string(), File { disk, text });
        }
        self.parse(file);
    }

    /// Edit the file of `key` through `work`.
    fn edit(
        &mut self,
        key: &str,
        label: String,
        open: Option<String>,
        work: impl FnOnce(&mut DocumentMut) -> Result<(), String>,
    ) -> Result<(), String> {
        let file = self
            .file_of(key)
            .ok_or_else(|| format!("there is no {key}"))?
            .to_string();
        let mut doc = self
            .parsed
            .get(&file)
            .cloned()
            .ok_or_else(|| format!("{file} cannot be read"))?;
        work(&mut doc)?;
        self.commit(label, vec![(file, Some(doc.to_string()))], vec![], open)
    }

    /// Set a field, or with `None` leave it out. `typing` joins it to the step before if that set the same field.
    pub fn set(
        &mut self,
        key: &str,
        path: &[Step],
        value: Option<&Value>,
        typing: bool,
    ) -> Result<(), String> {
        let name = toml_ops::path_text(path);
        let verb = if value.is_some() { "Set" } else { "Clear" };
        let open = typing.then(|| format!("{key} {name}"));
        self.edit(key, format!("{verb} {name} of {key}"), open, |doc| {
            toml_ops::set(doc, key, path, value)
        })
    }

    /// Put a value into a list before place `at`. `headed`: a list that is not there yet gets a header per element.
    pub fn insert(
        &mut self,
        key: &str,
        path: &[Step],
        at: usize,
        value: &Value,
        headed: bool,
    ) -> Result<(), String> {
        let label = format!("Add to {} of {key}", toml_ops::path_text(path));
        self.edit(key, label, None, |doc| {
            toml_ops::insert(doc, key, path, at, value, headed)
        })
    }

    pub fn shift(
        &mut self,
        key: &str,
        path: &[Step],
        from: usize,
        to: usize,
    ) -> Result<(), String> {
        let label = format!("Reorder {} of {key}", toml_ops::path_text(path));
        self.edit(key, label, None, |doc| {
            toml_ops::shift(doc, key, path, from, to)
        })
    }

    /// Why `key` cannot be the name of something new, if it cannot.
    pub fn refuses_name(&self, key: &str) -> Option<String> {
        let Some((kind, name)) = key.split_once('.') else {
            return Some("a key is kind.name".into());
        };
        if Kind::from_prefix(kind).is_none() {
            return Some(format!("there is no kind {kind:?}"));
        }
        if !valid_name(name) {
            return Some("use a lowercase letter, then lowercase letters, digits or _".into());
        }
        if let Some(file) = self.file_of(key) {
            return Some(format!("{key} is already in {file}"));
        }
        let retired = self.lock().is_ok_and(|lock| lock.is_retired(key));
        (retired && !self.parked.contains(key))
            .then(|| format!("{key} was used and removed before: old saves may know it"))
    }

    /// Add a definition with these fields to `file`, a copy of `like` if given (standing right after it if in the same file).
    pub fn create(
        &mut self,
        key: &str,
        file: &str,
        like: Option<&str>,
        fields: &InlineTable,
    ) -> Result<(), String> {
        if let Some(why) = self.refuses_name(key) {
            return Err(why);
        }
        if !store::is_good_label(file) {
            return Err(format!("{file} is not a file under data/"));
        }
        let copied = match like {
            Some(like) => {
                let doc = self.file_of(like).and_then(|f| self.parsed.get(f));
                let item = doc.and_then(|d| toml_ops::entry(d, like)).cloned();
                Some(item.ok_or_else(|| format!("there is no {like}"))?)
            }
            None => None,
        };
        let mut doc = match self.files.get(file).and_then(|f| f.text.as_ref()) {
            Some(_) => self
                .parsed
                .get(file)
                .cloned()
                .ok_or_else(|| format!("{file} cannot be read"))?,
            None => DocumentMut::new(),
        };
        toml_ops::add(&mut doc, key, copied, fields, like)?;
        let texts = vec![(file.to_string(), Some(doc.to_string()))];
        self.commit(format!("Add {key}"), texts, vec![], None)
    }

    pub fn delete(&mut self, key: &str) -> Result<(), String> {
        self.edit(key, format!("Remove {key}"), None, |doc| {
            toml_ops::remove(doc, key).map(drop)
        })
    }

    /// Give a definition another name, wherever it is written: data, maps, scripts. Answers how many places changed.
    pub fn rename(&mut self, old: &str, new: &str) -> Result<usize, String> {
        if old.split_once('.').map(|k| k.0) != new.split_once('.').map(|k| k.0) {
            return Err(format!("{old} and {new} are different kinds"));
        }
        if !self.contains(old) {
            return Err(format!("there is no {old}"));
        }
        if let Some(why) = self.refuses_name(new) {
            return Err(why);
        }
        for (folder, kind) in [("maps", "toml"), ("scripts", "luau")] {
            for (file, text) in store::read_folder(&self.root, folder, kind)? {
                if file == crate::content::TYPINGS_FILE || self.files.contains_key(&file) {
                    continue;
                }
                let held = File {
                    disk: Some(text.clone()),
                    text: Some(text),
                };
                self.files.insert(file, held);
            }
        }
        let mut pairs = vec![(old.to_string(), new.to_string())];
        // The var a quest declares for itself has its name.
        if let (Some(from), Some(to)) = (old.strip_prefix("quest."), new.strip_prefix("quest."))
            && !self.contains(&format!("var.{from}"))
        {
            pairs.push((format!("var.{from}"), format!("var.{to}")));
        }
        let mut places = 0;
        let mut texts = Vec::new();
        for (file, held) in &self.files {
            let Some(text) = &held.text else { continue };
            let mut out = text.clone();
            for (from, to) in &pairs {
                let (next, count) = toml_ops::replace_quoted(&out, from, to);
                out = next;
                places += count;
                if is_data(file) {
                    out = toml_ops::replace_headers(&out, from, to);
                }
            }
            if let (Some(from), Some(to), false) = (
                old.strip_prefix("quest."),
                new.strip_prefix("quest."),
                is_data(file),
            ) {
                out = out.replace(&format!("Stage.{from}."), &format!("Stage.{to}."));
            }
            if out != *text {
                texts.push((file.clone(), Some(out)));
            }
        }
        self.commit(format!("Rename {old} to {new}"), texts, pairs, None)?;
        self.let_go();
        Ok(places)
    }

    /// Whether every file is still as a step left it: maps and scripts are edited elsewhere too.
    fn stands(&self, wanted: impl Iterator<Item = (String, Option<String>)>) -> Result<(), String> {
        for (file, text) in wanted {
            let now = match self.files.get(&file) {
                Some(held) => held.text.clone(),
                None => store::read_if_there(&self.root.join(&file))?,
            };
            if now != text {
                return Err(format!("{file} has changed since"));
            }
        }
        Ok(())
    }

    /// Take the last step back and answer what it was, if there is one.
    pub fn undo(&mut self) -> Result<Option<String>, String> {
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
        let label = edit.label.clone();
        self.redo.push(edit);
        self.write_journal();
        Ok(Some(label))
    }

    pub fn redo(&mut self) -> Result<Option<String>, String> {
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
        let label = edit.label.clone();
        self.undo.push(Edit { open: None, ..edit });
        self.write_journal();
        Ok(Some(label))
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

    /// The keys whose definitions differ from the disk's.
    pub fn changed_keys(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for file in self.dirty() {
            let disk = self.files.get(&file).and_then(|f| f.disk.as_deref());
            let was: Option<DocumentMut> = disk.and_then(|t| t.parse().ok());
            let Some(now) = self.parsed.get(&file) else {
                continue;
            };
            for key in keys_of(now) {
                let before = was.as_ref().and_then(|d| toml_ops::entry(d, &key));
                let after = toml_ops::entry(now, &key);
                if meaning(before) != meaning(after) {
                    out.insert(key);
                }
            }
        }
        out
    }

    /// The texts of the data files as edited.
    fn texts(&self) -> Vec<(&str, &str)> {
        let data = self.files.iter().filter(|(file, _)| is_data(file));
        data.filter_map(|(file, held)| Some((file.as_str(), held.text.as_deref()?)))
            .collect()
    }

    /// Everything the server would refuse, then texts still to be written.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out: Vec<Problem> = match load_texts(&self.texts()) {
            Ok(_) => Vec::new(),
            Err(errors) => errors.into_iter().map(Problem::from).collect(),
        };
        for (file, held) in &self.files {
            if !is_data(file) && !is_script(file) {
                continue;
            }
            let Some(text) = held.text.as_deref() else {
                continue;
            };
            let mut key = None;
            for (number, line) in (1..).zip(text.lines()) {
                if let Some(header) = line.strip_prefix('[').filter(|_| is_data(file)) {
                    let name = header.trim_start_matches('[').split(']').next();
                    key = name.map(|n| n.splitn(3, '.').take(2).collect::<Vec<_>>().join("."));
                }
                if line.contains("\"TODO") {
                    out.push(Problem {
                        error: false,
                        file: file.clone(),
                        line: Some(number),
                        key: key.clone(),
                        message: "a text still says TODO".into(),
                    });
                }
            }
        }
        out
    }
}

impl From<ContentError> for Problem {
    fn from(error: ContentError) -> Problem {
        Problem {
            error: true,
            file: error.file,
            line: error.line,
            key: error.key,
            message: error.message,
        }
    }
}
