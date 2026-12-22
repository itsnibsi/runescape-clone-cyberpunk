//! Reading `content/ui/**/*.toml`. Every problem is reported with the line of the value it is about.

use super::{Theme, Ui, theme, window};
use crate::content::{ContainerDef, ContentError, ErrorKind, did_you_mean, valid_name};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Under the content directory. No such folder means no interface files.
pub const UI_DIR: &str = "ui";

/// Something wrong at `path`, the keys that lead to it (a number for a place in a list).
pub(super) struct Problem {
    pub kind: ErrorKind,
    pub path: Vec<String>,
    pub message: String,
}

/// Where problems are collected while one table is read.
pub(super) struct Report<'a> {
    pub path: Vec<String>,
    pub found: &'a mut Vec<Problem>,
}

impl Report<'_> {
    /// The same report, one key further in.
    pub fn at(&mut self, key: impl ToString) -> Report<'_> {
        let mut path = self.path.clone();
        path.push(key.to_string());
        Report {
            path,
            found: self.found,
        }
    }

    pub fn wrong(&mut self, message: impl Into<String>) {
        self.add(ErrorKind::Definition, message);
    }

    /// A name that leads nowhere, with the one it was probably meant to be.
    pub fn missing<'a>(
        &mut self,
        what: &str,
        name: &str,
        known: impl IntoIterator<Item = &'a str>,
    ) {
        let hint = did_you_mean(name, known);
        self.add(
            ErrorKind::Reference,
            format!("there is no {what} `{name}`{hint}"),
        );
    }

    pub fn add(&mut self, kind: ErrorKind, message: impl Into<String>) {
        self.found.push(Problem {
            kind,
            path: self.path.clone(),
            message: message.into(),
        });
    }

    /// `value`, or a problem saying that `key` is missing.
    pub fn need<T>(&mut self, value: Option<T>, key: &str) -> Option<T> {
        if value.is_none() {
            self.wrong(format!("`{key}` is missing"));
        }
        value
    }

    pub fn table(&mut self, value: toml::Value) -> Option<toml::Table> {
        if let toml::Value::Table(table) = value {
            return Some(table);
        }
        self.wrong("expected a table");
        None
    }

    /// Whether `name` can name something.
    pub fn name(&mut self, name: &str) -> bool {
        let good = valid_name(name);
        if !good {
            self.add(
                ErrorKind::Key,
                "bad name: use a lowercase letter, then lowercase letters, digits or _",
            );
        }
        good
    }

    /// Read a table whose keys are all optional. A key that does not read is named, each with its own line.
    pub fn read<T: DeserializeOwned>(&mut self, table: toml::Table) -> Option<T> {
        if let Ok(value) = toml::Value::Table(table.clone()).try_into() {
            return Some(value);
        }
        for (key, value) in table {
            let alone = toml::Table::from_iter([(key.clone(), value)]);
            if let Err(e) = toml::Value::Table(alone).try_into::<T>() {
                let message = e.message().to_string();
                self.at(key).wrong(message);
            }
        }
        None
    }
}

/// Read and check every file. `containers` are the content's, by key: a window that places named slots must place all.
pub fn load_ui(
    root: &Path,
    containers: &BTreeMap<String, ContainerDef>,
) -> Result<Ui, Vec<ContentError>> {
    let texts = read_ui_texts(root)?;
    let texts: Vec<(&str, &str)> = texts.iter().map(|(l, t)| (&**l, &**t)).collect();
    load_ui_texts(&texts, containers)
}

/// The text of every file, with its path relative to the content directory, in order.
pub fn read_ui_texts(root: &Path) -> Result<Vec<(String, String)>, Vec<ContentError>> {
    let mut texts = Vec::new();
    let mut unread = Vec::new();
    let mut folders = vec![(root.join(UI_DIR), UI_DIR.to_string())];
    while let Some((folder, label)) = folders.pop() {
        if !folder.exists() {
            continue;
        }
        let failed = |label: &str, e: std::io::Error| {
            ContentError::new(ErrorKind::Syntax, label, None, format!("cannot read: {e}"))
        };
        let entries = match fs::read_dir(&folder).and_then(|d| d.collect::<Result<Vec<_>, _>>()) {
            Ok(entries) => entries,
            Err(e) => {
                unread.push(failed(&label, e));
                continue;
            }
        };
        for entry in entries {
            let path = entry.path();
            let label = format!("{label}/{}", entry.file_name().to_string_lossy());
            if path.is_dir() {
                folders.push((path, label));
            } else if path.extension().is_some_and(|e| e == "toml") {
                match fs::read_to_string(&path) {
                    Ok(text) => texts.push((label, text)),
                    Err(e) => unread.push(failed(&label, e)),
                }
            }
        }
    }
    if !unread.is_empty() {
        return Err(unread);
    }
    texts.sort();
    Ok(texts)
}

/// `load_ui` from texts in hand, each with its path relative to the content directory.
pub fn load_ui_texts(
    files: &[(&str, &str)],
    containers: &BTreeMap<String, ContainerDef>,
) -> Result<Ui, Vec<ContentError>> {
    let mut ui = Ui::default();
    let mut errors = Vec::new();
    for &(file, text) in files {
        let mut found = Vec::new();
        let text = text.trim_start_matches('\u{feff}');
        match text.parse::<toml::Table>() {
            Ok(table) => read_file(&mut ui, file, table, containers, &mut found),
            Err(e) => {
                let mut error = ContentError::new(ErrorKind::Syntax, file, None, e.message());
                error.line = e.span().and_then(|span| line_at(text, span.start));
                errors.push(error);
            }
        }
        errors.extend(found.into_iter().map(|p| placed(file, text, p)));
    }
    // What needs every file, and so only makes sense once each reads by itself.
    if errors.is_empty() {
        let mut found = Vec::new();
        window::check_together(&ui, &mut found);
        for problem in found {
            let owner = problem.path.iter().take(2).cloned().collect::<Vec<_>>();
            let file = ui
                .files
                .get(&owner.join("."))
                .map_or(UI_DIR, String::as_str);
            let text = files.iter().find(|(f, _)| *f == file).map_or("", |f| f.1);
            errors.push(placed(file, text, problem));
        }
    }
    if errors.is_empty() {
        Ok(ui)
    } else {
        errors.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
        Err(errors)
    }
}

fn read_file(
    ui: &mut Ui,
    file: &str,
    table: toml::Table,
    containers: &BTreeMap<String, ContainerDef>,
    found: &mut Vec<Problem>,
) {
    let mut top = Report {
        path: Vec::new(),
        found,
    };
    for (kind, value) in table {
        let mut report = top.at(&kind);
        if !["window", "theme"].contains(&kind.as_str()) {
            let hint = did_you_mean(&kind, ["window", "theme"]);
            report.wrong(format!("expected `window` or `theme`{hint}"));
            continue;
        }
        let Some(entries) = report.table(value) else {
            continue;
        };
        for (id, value) in entries {
            let mut report = report.at(&id);
            let key = format!("{kind}.{id}");
            if let Some(first) = ui.files.get(&key) {
                let message = format!("already defined in {first}; all of it goes in one file");
                report.add(ErrorKind::Key, message);
                continue;
            }
            ui.files.insert(key, file.to_string());
            if !report.name(&id) {
                continue;
            }
            let Some(value) = report.table(value) else {
                continue;
            };
            if kind == "window" {
                if let Some(window) = window::read(value, containers, &mut report) {
                    ui.windows.insert(id, window);
                }
            } else if let Some(theme) = Theme::read(value, &mut report) {
                ui.themes.insert(id, theme);
            }
        }
    }
}

/// Say that `key` is not one of `owner`'s, and which it was probably meant to be.
pub(super) fn unknown_key(report: &mut Report<'_>, key: &str, known: &[&str], owner: &str) {
    let hint = did_you_mean(key, known.iter().copied());
    report
        .at(key)
        .wrong(format!("`{key}` is not a key of {owner}{hint}"));
}

/// A problem as an error of `file`: its key is the table it is in, its line that of the value.
fn placed(file: &str, text: &str, problem: Problem) -> ContentError {
    let nested = problem
        .path
        .get(2)
        .is_some_and(|part| theme::TABLES.contains(&part.as_str()) || part == "node");
    let owner = problem.path.len().min(if nested { 4 } else { 2 });
    let key = problem.path[..owner].join(".");
    let key = Some(key.as_str()).filter(|k| !k.is_empty());
    let mut error = ContentError::new(problem.kind, file, key, problem.message);
    error.line = line_of(text, &problem.path);
    error
}

/// The line of what `path` leads to, or of the last part of it that is there.
fn line_of(text: &str, path: &[String]) -> Option<u32> {
    let document = toml_edit::Document::parse(text).ok()?;
    let mut at = None;
    let mut item = document.as_item();
    for part in path {
        if let Some((key, inner)) = item.as_table_like().and_then(|t| t.get_key_value(part)) {
            at = key.span().or_else(|| inner.span()).or(at);
            item = inner;
            continue;
        }
        let element = part.parse::<usize>().ok().zip(item.as_array());
        if let Some(value) = element.and_then(|(i, array)| array.get(i)) {
            at = value.span().or(at);
        }
        break;
    }
    line_at(text, at?.start)
}

/// The 1-based line holding byte `offset`.
fn line_at(text: &str, offset: usize) -> Option<u32> {
    let before = text.get(..offset.min(text.len()))?;
    u32::try_from(before.matches('\n').count() + 1).ok()
}
