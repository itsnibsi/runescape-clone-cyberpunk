//! `DataDocument`, the data editor's binding over `shared::data_edit` (`docs/design/data-editor.md`). This file only
//! converts between Godot's values and the document's. What can fail answers why, or "" when it did not.

use crate::edited::{
    from_variant, path_of, problem_dict, recovery, saved, stepped, strings, table_of, to_variant,
    why,
};
use godot::prelude::*;
use shared::content::Kind;
use shared::data_edit::DataDocument as Document;
use std::path::Path;

const NOT_OPEN: &str = "no content folder is open";

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct DataDocument {
    document: Option<Document>,
    error: String,
}

impl DataDocument {
    fn edit(&mut self, work: impl FnOnce(&mut Document) -> Result<(), String>) -> GString {
        let Some(document) = &mut self.document else {
            return NOT_OPEN.into();
        };
        let done = work(document);
        if let Some(error) = document.take_journal_error()
            && error != self.error
        {
            godot_warn!("unsaved data work is not being kept for recovery: {error}");
            self.error = error;
        }
        why(done)
    }
}

#[godot_api]
impl DataDocument {
    #[func]
    fn open(&mut self, content_dir: GString) -> GString {
        match Document::open(Path::new(&content_dir.to_string())) {
            Ok(document) => {
                self.document = Some(document);
                GString::new()
            }
            Err(error) => error.as_str().into(),
        }
    }

    /// Where unsaved work is kept; what an earlier run left there is then in `recovery()`.
    #[func]
    fn set_recovery_dir(&mut self, dir: GString) {
        if let Some(document) = &mut self.document {
            document.set_recovery_dir(Path::new(&dir.to_string()));
        }
    }

    /// `{when (seconds since 1970), files, stale}`, or empty.
    #[func]
    fn recovery(&self) -> VarDictionary {
        recovery(self.document.as_ref().and_then(Document::recovery))
    }

    #[func]
    fn recover(&mut self) -> GString {
        self.edit(Document::recover)
    }

    #[func]
    fn discard_recovery(&mut self) {
        if let Some(document) = &mut self.document {
            document.discard_recovery();
        }
    }

    /// The keys of `item`, `npc`, ..., in the order they are written.
    #[func]
    fn keys(&self, kind: GString) -> PackedStringArray {
        let kind = Kind::from_prefix(&kind.to_string());
        match (&self.document, kind) {
            (Some(document), Some(kind)) => strings(document.keys(kind)),
            _ => PackedStringArray::new(),
        }
    }

    /// The fields written for a key; what is left out is not there.
    #[func]
    fn value(&self, key: GString) -> VarDictionary {
        let value = self
            .document
            .as_ref()
            .and_then(|d| d.value(&key.to_string()));
        let found = value.and_then(|v| to_variant(&v).try_to::<VarDictionary>().ok());
        found.unwrap_or_default()
    }

    #[func]
    fn has(&self, key: GString) -> bool {
        let document = self.document.as_ref();
        document.is_some_and(|d| d.contains(&key.to_string()))
    }

    #[func]
    fn file_of(&self, key: GString) -> GString {
        let document = self.document.as_ref();
        let file = document.and_then(|d| d.file_of(&key.to_string()));
        file.unwrap_or_default().into()
    }

    #[func]
    fn line_of(&self, key: GString) -> i64 {
        let document = self.document.as_ref();
        let line = document.and_then(|d| d.line_of(&key.to_string()));
        i64::from(line.unwrap_or(0))
    }

    #[func]
    fn files(&self) -> PackedStringArray {
        strings(
            self.document
                .as_ref()
                .map(Document::files)
                .unwrap_or_default(),
        )
    }

    /// `path`: names and places, `["stock", 0, "count"]`. `typing` joins it to the step before on the same field.
    #[func]
    fn set_value(&mut self, key: GString, path: VarArray, value: Variant, typing: bool) -> GString {
        self.edit(|d| {
            let value = from_variant(&value)?;
            d.set(&key.to_string(), &path_of(&path)?, Some(&value), typing)
        })
    }

    /// Leave a field out, or take an element out of a list.
    #[func]
    fn clear(&mut self, key: GString, path: VarArray) -> GString {
        self.edit(|d| d.set(&key.to_string(), &path_of(&path)?, None, false))
    }

    /// Put `value` in the list at `path` before place `at`. `headed` lists have a `[[header]]` for each element.
    #[func]
    fn insert(
        &mut self,
        key: GString,
        path: VarArray,
        at: i64,
        value: Variant,
        headed: bool,
    ) -> GString {
        self.edit(|d| {
            let at = usize::try_from(at).unwrap_or(0);
            let value = from_variant(&value)?;
            d.insert(&key.to_string(), &path_of(&path)?, at, &value, headed)
        })
    }

    #[func]
    fn shift(&mut self, key: GString, path: VarArray, from: i64, to: i64) -> GString {
        self.edit(|d| {
            let at = |n: i64| usize::try_from(n).map_err(|_| "no such place".to_string());
            d.shift(&key.to_string(), &path_of(&path)?, at(from)?, at(to)?)
        })
    }

    /// Why nothing new can be called this, or "".
    #[func]
    fn refuses_name(&self, key: GString) -> GString {
        let document = self.document.as_ref();
        let refusal = document.and_then(|d| d.refuses_name(&key.to_string()));
        refusal.unwrap_or_default().as_str().into()
    }

    /// Add a definition to `file`, a copy of `like` unless that is "", with these fields set.
    #[func]
    fn create(
        &mut self,
        key: GString,
        file: GString,
        like: GString,
        fields: VarDictionary,
    ) -> GString {
        self.edit(|d| {
            let like = like.to_string();
            let like = Some(like.as_str()).filter(|l| !l.is_empty());
            let fields = table_of(&fields)?;
            d.create(&key.to_string(), &file.to_string(), like, &fields)
        })
    }

    #[func]
    fn delete(&mut self, key: GString) -> GString {
        self.edit(|d| d.delete(&key.to_string()))
    }

    /// Rename it wherever it is written: `{error, places}`.
    #[func]
    fn rename(&mut self, old: GString, new: GString) -> VarDictionary {
        let mut places = 0;
        let error = self.edit(|d| {
            places = d.rename(&old.to_string(), &new.to_string())?;
            Ok(())
        });
        vdict! { "error" => &error, "places" => i64::try_from(places).unwrap_or(i64::MAX) }
    }

    /// `{label, error}`; both empty when there was nothing to undo.
    #[func]
    fn undo(&mut self) -> VarDictionary {
        stepped(self.document.as_mut().map_or(Ok(None), Document::undo))
    }

    #[func]
    fn redo(&mut self) -> VarDictionary {
        stepped(self.document.as_mut().map_or(Ok(None), Document::redo))
    }

    #[func]
    fn undo_label(&self) -> GString {
        let label = self.document.as_ref().and_then(Document::undo_label);
        label.unwrap_or_default().into()
    }

    #[func]
    fn redo_label(&self) -> GString {
        let label = self.document.as_ref().and_then(Document::redo_label);
        label.unwrap_or_default().into()
    }

    /// The text of a server script (`scripts/server/….luau`) as edited, "" if there is none.
    #[func]
    fn script_text(&mut self, file: GString) -> GString {
        let read = self.document.as_mut().map(|d| d.script(&file.to_string()));
        read.and_then(Result::ok)
            .flatten()
            .unwrap_or_default()
            .as_str()
            .into()
    }

    /// Write a server script; `typing` joins it to the step before. Answers what stopped it, or "".
    #[func]
    fn write_script(&mut self, file: GString, text: GString, typing: bool) -> GString {
        self.edit(|d| d.set_script(&file.to_string(), &text.to_string(), typing))
    }

    /// The server scripts there are.
    #[func]
    fn scripts(&self) -> PackedStringArray {
        let files = self.document.as_ref().map(Document::scripts);
        strings(files.and_then(Result::ok).unwrap_or_default())
    }

    /// The files that saving would write.
    #[func]
    fn dirty(&self) -> PackedStringArray {
        strings(
            self.document
                .as_ref()
                .map(Document::dirty)
                .unwrap_or_default(),
        )
    }

    /// The keys that differ from what is on disk.
    #[func]
    fn changed_keys(&self) -> PackedStringArray {
        let document = self.document.as_ref();
        strings(document.map(Document::changed_keys).unwrap_or_default())
    }

    /// `{severity, file, line, key, message}` of everything the server would refuse, and of texts left to write.
    #[func]
    fn problems(&self) -> VarArray {
        let problems = self.document.as_ref().map(Document::problems);
        problems
            .unwrap_or_default()
            .iter()
            .map(problem_dict)
            .collect()
    }

    /// `{key ("" for a map or script), file, line, count}` of everything that names `key`.
    #[func]
    fn uses(&self, key: GString) -> VarArray {
        let document = self.document.as_ref();
        let uses = document.and_then(|d| d.uses(&key.to_string()).ok());
        let uses = uses.unwrap_or_default();
        uses.iter()
            .map(|one| {
                vdict! {
                    "key" => one.key.as_deref().unwrap_or_default(),
                    "file" => one.file.as_str(),
                    "line" => i64::from(one.line),
                    "count" => i64::from(one.count),
                }
                .to_variant()
            })
            .collect()
    }

    /// `[x, y, level]` of every tile the maps put `key` on.
    #[func]
    fn places(&self, key: GString) -> VarArray {
        let document = self.document.as_ref();
        let places = document.and_then(|d| d.places(&key.to_string()).ok());
        let places = places.unwrap_or_default().into_iter();
        places
            .map(|(x, y, level)| varray![x, y, level].to_variant())
            .collect()
    }

    /// Read again what changed on disk and is not edited here, and answer those files.
    #[func]
    fn refresh(&mut self) -> PackedStringArray {
        let read = self.document.as_mut().map(Document::refresh);
        strings(read.and_then(Result::ok).unwrap_or_default())
    }

    /// Give up the edits of a file for what is on disk.
    #[func]
    fn take_disk(&mut self, file: GString) -> GString {
        self.edit(|d| d.take_disk(&file.to_string()))
    }

    /// `{ok, error, written, conflicts, problems, new_ids, retired}`. Nothing is written unless `ok`.
    #[func]
    fn save(&mut self) -> VarDictionary {
        let Some(document) = &mut self.document else {
            return vdict! { "ok" => false, "error" => NOT_OPEN };
        };
        saved(&document.save())
    }
}
