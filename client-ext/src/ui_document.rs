//! `UiDocument`, the interface editor's binding over `shared::ui::UiDocument` (`docs/design/ui-editor.md`). This file only
//! converts between Godot's values and the document's. What can fail answers why, or "" when it did not. An `owner` is
//! `window.<id>` or `theme.<id>`.

use crate::edited::{
    from_variant, path_of, problem_dict, recovery, saved, stepped, strings, to_variant, why,
};
use crate::ui_files::UiFiles;
use godot::prelude::*;
use shared::data_edit::Problem;
use shared::ui::{
    UiDocument as Document, data_for, intents_for, node_keys, node_types, usual_style, window_keys,
};
use std::path::Path;

const NOT_OPEN: &str = "no content folder is open";

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct UiDocument {
    document: Option<Document>,
    error: String,
}

fn place(at: i64) -> usize {
    usize::try_from(at).unwrap_or(0)
}

impl UiDocument {
    fn edit(&mut self, work: impl FnOnce(&mut Document) -> Result<(), String>) -> GString {
        let Some(document) = &mut self.document else {
            return NOT_OPEN.into();
        };
        let done = work(document);
        if let Some(error) = document.take_journal_error()
            && error != self.error
        {
            godot_warn!("unsaved interface work is not being kept for recovery: {error}");
            self.error = error;
        }
        why(done)
    }

    /// An edit that makes a part: `{name, error}`.
    fn make(
        &mut self,
        work: impl FnOnce(&mut Document) -> Result<String, String>,
    ) -> VarDictionary {
        let mut name = String::new();
        let error = self.edit(|d| {
            name = work(d)?;
            Ok(())
        });
        vdict! { "name" => name.as_str(), "error" => &error }
    }
}

#[godot_api]
impl UiDocument {
    #[func]
    fn open(&mut self, content_dir: GString) -> GString {
        why(Document::open(Path::new(&content_dir.to_string())).map(|d| self.document = Some(d)))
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

    /// Every owner in the files as edited.
    #[func]
    fn owners(&self) -> PackedStringArray {
        let owners = self.document.as_ref().map(Document::owners);
        strings(owners.unwrap_or_default().into_iter().map(|(id, _)| id))
    }

    /// Every window that a file may speak of.
    #[func]
    fn window_names(&self) -> PackedStringArray {
        let names = self.document.as_ref().map(Document::window_names);
        strings(names.unwrap_or_default())
    }

    #[func]
    fn file_of(&self, owner: GString) -> GString {
        let document = self.document.as_ref();
        let file = document.and_then(|d| d.file_of(&owner.to_string()));
        file.unwrap_or_default().as_str().into()
    }

    /// Everything written for an owner; empty if there is no such one, or it cannot be read.
    #[func]
    fn value(&self, owner: GString) -> VarDictionary {
        let document = self.document.as_ref();
        let value = document.and_then(|d| d.value(&owner.to_string()));
        let found = value.and_then(|v| to_variant(&v).try_to::<VarDictionary>().ok());
        found.unwrap_or_default()
    }

    /// The text of a file as edited.
    #[func]
    fn text(&self, file: GString) -> GString {
        let file = file.to_string();
        let texts = self.document.as_ref().map(Document::texts);
        let texts = texts.unwrap_or_default().into_iter();
        let mut found = texts.filter(|(name, _)| *name == file);
        found.next().map_or("", |(_, text)| text).into()
    }

    /// The files as edited, for windows to be made from; null while something in them is wrong.
    #[func]
    fn files(&self) -> Option<Gd<UiFiles>> {
        let document = self.document.as_ref()?;
        let ui = document.read().ok()?;
        Some(UiFiles::holding(ui, document.slot_counts()))
    }

    // ---- what can be written ----

    #[func]
    fn node_types(&self) -> PackedStringArray {
        strings(node_types())
    }

    /// The keys a node of this type may have, each with whether it must have it.
    #[func]
    fn node_keys(&self, kind: GString) -> VarDictionary {
        let mut out = VarDictionary::new();
        for (key, must) in node_keys(&kind.to_string()) {
            out.set(key, must);
        }
        out
    }

    #[func]
    fn window_keys(&self, place: GString) -> PackedStringArray {
        strings(window_keys(&place.to_string()))
    }

    #[func]
    fn usual_style(&self, kind: GString) -> GString {
        usual_style(&kind.to_string()).into()
    }

    /// The data names a node of this type can show.
    #[func]
    fn data_for(&self, kind: GString) -> PackedStringArray {
        strings(data_for(&kind.to_string()))
    }

    /// The intents that may stand in `place` (`button`, `on_close`, `drag`, `menu`), the last two of slots with `data`.
    #[func]
    fn intents_for(&self, place: GString, data: GString) -> PackedStringArray {
        strings(intents_for(&place.to_string(), &data.to_string()))
    }

    // ---- edits ----

    /// `path`: names and places, `["node", "stored", "menu", 0, "verb"]`. `typing` joins it to the step before on the same
    /// field.
    #[func]
    fn set_value(
        &mut self,
        owner: GString,
        path: VarArray,
        value: Variant,
        typing: bool,
    ) -> GString {
        self.edit(|d| {
            let value = from_variant(&value)?;
            d.set(&owner.to_string(), &path_of(&path)?, Some(&value), typing)
        })
    }

    /// Leave a field out, or take an element out of a list.
    #[func]
    fn clear(&mut self, owner: GString, path: VarArray) -> GString {
        self.edit(|d| d.set(&owner.to_string(), &path_of(&path)?, None, false))
    }

    #[func]
    fn insert(&mut self, owner: GString, path: VarArray, at: i64, value: Variant) -> GString {
        self.edit(|d| {
            let value = from_variant(&value)?;
            d.insert(&owner.to_string(), &path_of(&path)?, place(at), &value)
        })
    }

    #[func]
    fn shift(&mut self, owner: GString, path: VarArray, from: i64, to: i64) -> GString {
        self.edit(|d| d.shift(&owner.to_string(), &path_of(&path)?, place(from), place(to)))
    }

    /// A new part of this type inside `parent`, before place `at`: `{name, error}`.
    #[func]
    fn add_part(
        &mut self,
        window: GString,
        kind: GString,
        parent: GString,
        at: i64,
    ) -> VarDictionary {
        let (window, kind, parent) = (window.to_string(), kind.to_string(), parent.to_string());
        self.make(|d| d.add(&window, &kind, &parent, place(at)))
    }

    #[func]
    fn remove_part(&mut self, window: GString, name: GString) -> GString {
        self.edit(|d| d.remove(&window.to_string(), &name.to_string()))
    }

    /// Hang a part into `parent`, before what is at place `at` there now.
    #[func]
    fn move_part(&mut self, window: GString, name: GString, parent: GString, at: i64) -> GString {
        let (window, name, parent) = (window.to_string(), name.to_string(), parent.to_string());
        self.edit(|d| d.move_to(&window, &name, &parent, place(at)))
    }

    #[func]
    fn rename_part(&mut self, window: GString, old: GString, new: GString) -> GString {
        self.edit(|d| d.rename(&window.to_string(), &old.to_string(), &new.to_string()))
    }

    /// A copy of a part and all in it, right after it: `{name, error}`.
    #[func]
    fn duplicate_part(&mut self, window: GString, name: GString) -> VarDictionary {
        self.make(|d| d.duplicate(&window.to_string(), &name.to_string()))
    }

    /// A `row`, `column` or `panel` around a part: `{name, error}`.
    #[func]
    fn wrap_part(&mut self, window: GString, name: GString, kind: GString) -> VarDictionary {
        self.make(|d| d.wrap(&window.to_string(), &name.to_string(), &kind.to_string()))
    }

    /// Start a window in a file of its own.
    #[func]
    fn create_window(&mut self, id: GString) -> GString {
        self.edit(|d| d.create(&id.to_string()))
    }

    // ---- undo, disk ----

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

    /// The files that saving would write.
    #[func]
    fn dirty(&self) -> PackedStringArray {
        let dirty = self.document.as_ref().map(Document::dirty);
        strings(dirty.unwrap_or_default())
    }

    /// `{severity, file, line, key, message}`; a key is `window.bank.node.stored.menu.0`.
    #[func]
    fn problems(&self) -> VarArray {
        let problems = self.document.as_ref().map(Document::problems);
        let problems: Vec<Problem> = problems.unwrap_or_default();
        problems.iter().map(problem_dict).collect()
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

    /// `{ok, error, written, conflicts, problems, ...}`. Nothing is written unless `ok`.
    #[func]
    fn save(&mut self) -> VarDictionary {
        let Some(document) = &mut self.document else {
            return vdict! { "ok" => false, "error" => NOT_OPEN };
        };
        saved(&document.save())
    }
}
