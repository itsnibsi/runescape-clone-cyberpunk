//! `MapDocument`, the map editor's binding (`docs/design/map-editor.md`, "API"). Every signature of the spec, not yet
//! wired to the document: queries answer empty and edits answer a failed Delta that says so.

use godot::prelude::*;

/// What a stubbed edit answers.
fn not_yet(method: &str) -> VarDictionary {
    let error = format!("MapDocument.{method} is not implemented yet");
    let squares = VarArray::new();
    vdict! {
        "ok" => false,
        "error" => error.as_str(),
        "squares" => &squares,
        "zones" => false,
        "backup" => "",
    }
}

/// What a stubbed save answers.
fn not_saved(method: &str) -> VarDictionary {
    let error = format!("MapDocument.{method} is not implemented yet");
    let none = PackedStringArray::new();
    let problems = VarArray::new();
    vdict! {
        "ok" => false,
        "written" => &none,
        "error" => error.as_str(),
        "problems" => &problems,
        "conflicts" => &none,
        "backup" => "",
    }
}

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct MapDocument {
    base: Base<RefCounted>,
}

#[godot_api]
impl MapDocument {
    #[func]
    fn open(&mut self, _content_dir: GString) -> bool {
        false
    }

    #[func]
    fn last_error(&self) -> GString {
        "MapDocument is not implemented yet".into()
    }

    #[func]
    fn catalogue(&self) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn squares(&self) -> Array<Vector3i> {
        Array::new()
    }

    #[func]
    fn square(&self, _square: Vector2i, _level: i64) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn heights(&self, _square: Vector2i) -> PackedFloat32Array {
        PackedFloat32Array::new()
    }

    #[func]
    fn pick(&self, _tile: Vector2i, _level: i64) -> PackedInt64Array {
        PackedInt64Array::new()
    }

    #[func]
    fn in_rect(&self, _rect: Rect2i, _level: i64, _kinds: PackedStringArray) -> PackedInt64Array {
        PackedInt64Array::new()
    }

    #[func]
    fn entry(&self, _uid: i64) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn footprint(&self, _key: GString, _tile: Vector2i, _rot: i64) -> Array<Vector2i> {
        Array::new()
    }

    #[func]
    fn ground_at(&self, _tile: Vector2i, _level: i64) -> GString {
        ".".into()
    }

    #[func]
    fn corner_height(&self, _corner: Vector2i) -> i64 {
        0
    }

    #[func]
    fn loose_limits(&self, _key: GString) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn check_place(&self, _entries: VarArray) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn mirrored(&self, _entries: VarArray) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn set_mirror(&mut self, _axes: i64, _axis2: Vector2i) {}

    #[func]
    fn begin(&mut self, _label: GString) {}

    #[func]
    fn commit(&mut self) {}

    #[func]
    fn cancel(&mut self) -> VarDictionary {
        not_yet("cancel")
    }

    #[func]
    fn place(&mut self, _entries: VarArray) -> VarDictionary {
        not_yet("place")
    }

    #[func]
    fn erase(&mut self, _uids: PackedInt64Array) -> VarDictionary {
        not_yet("erase")
    }

    #[func]
    fn move_by(&mut self, _uids: PackedInt64Array, _by: Vector2i, _level_by: i64) -> VarDictionary {
        not_yet("move_by")
    }

    #[func]
    fn rotate(&mut self, _uids: PackedInt64Array, _turns: i64, _pivot2: Vector2i) -> VarDictionary {
        not_yet("rotate")
    }

    #[func]
    fn set_fields(&mut self, _uid: i64, _fields: VarDictionary) -> VarDictionary {
        not_yet("set_fields")
    }

    #[func]
    fn paint_ground(
        &mut self,
        _tiles: Array<Vector2i>,
        _level: i64,
        _surface: GString,
    ) -> VarDictionary {
        not_yet("paint_ground")
    }

    #[func]
    fn fill_ground(&mut self, _tile: Vector2i, _level: i64, _surface: GString) -> VarDictionary {
        not_yet("fill_ground")
    }

    #[func]
    fn paint_height(
        &mut self,
        _corners: Array<Vector2i>,
        _mode: GString,
        _amount: i64,
    ) -> VarDictionary {
        not_yet("paint_height")
    }

    #[func]
    fn wall_line(
        &mut self,
        _key: GString,
        _from: Vector2i,
        _to: Vector2i,
        _level: i64,
    ) -> VarDictionary {
        not_yet("wall_line")
    }

    #[func]
    fn wall_room(&mut self, _key: GString, _rect: Rect2i, _level: i64) -> VarDictionary {
        not_yet("wall_room")
    }

    #[func]
    fn set_spawn(&mut self, _tile: Vector2i) -> VarDictionary {
        not_yet("set_spawn")
    }

    #[func]
    fn create_square(&mut self, _square: Vector2i, _level: i64) -> VarDictionary {
        not_yet("create_square")
    }

    #[func]
    fn copy(
        &self,
        _uids: PackedInt64Array,
        _rect: Rect2i,
        _level: i64,
        _with_ground: bool,
    ) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn clip_entries(
        &self,
        _clip: VarDictionary,
        _at: Vector2i,
        _level: i64,
        _turns: i64,
    ) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn stamp(
        &mut self,
        _clip: VarDictionary,
        _at: Vector2i,
        _level: i64,
        _turns: i64,
    ) -> VarDictionary {
        not_yet("stamp")
    }

    #[func]
    fn undo(&mut self) -> VarDictionary {
        not_yet("undo")
    }

    #[func]
    fn redo(&mut self) -> VarDictionary {
        not_yet("redo")
    }

    #[func]
    fn undo_label(&self) -> GString {
        GString::new()
    }

    #[func]
    fn redo_label(&self) -> GString {
        GString::new()
    }

    #[func]
    fn problems(&mut self) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn dirty(&self) -> Array<Vector3i> {
        Array::new()
    }

    #[func]
    fn changed_on_disk(&self) -> Array<Vector3i> {
        Array::new()
    }

    #[func]
    fn reload_from_disk(&mut self, _squares: Array<Vector3i>) -> VarDictionary {
        not_yet("reload_from_disk")
    }

    #[func]
    fn save(&mut self, _force: bool) -> VarDictionary {
        not_saved("save")
    }

    #[func]
    fn save_over(&mut self) -> VarDictionary {
        not_saved("save_over")
    }

    #[func]
    fn vars(&self) -> PackedStringArray {
        PackedStringArray::new()
    }

    #[func]
    fn reflect(&mut self, _uids: PackedInt64Array) -> VarDictionary {
        not_yet("reflect")
    }

    #[func]
    fn twins(&self, _uids: PackedInt64Array) -> PackedInt64Array {
        PackedInt64Array::new()
    }

    #[func]
    fn replace_key(
        &mut self,
        _from: GString,
        _to: GString,
        _uids: PackedInt64Array,
    ) -> VarDictionary {
        not_yet("replace_key")
    }

    #[func]
    fn create_region(&mut self, _squares: Rect2i, _level: i64, _surface: GString) -> VarDictionary {
        not_yet("create_region")
    }

    #[func]
    fn zones(&self) -> VarArray {
        VarArray::new()
    }

    #[func]
    fn set_zone(&mut self, _index: i64, _zone: VarDictionary) -> VarDictionary {
        not_yet("set_zone")
    }

    #[func]
    fn set_recovery_dir(&mut self, _path: GString) {}

    #[func]
    fn recovery(&self) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn recover(&mut self) -> VarDictionary {
        not_yet("recover")
    }

    #[func]
    fn discard_recovery(&mut self) {}
}
