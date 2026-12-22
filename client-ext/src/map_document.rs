//! `MapDocument`, the map editor's binding (`docs/design/map-editor.md`, "API") over `shared::map_edit`. This file
//! only converts between Godot's values and the document's.

mod values;

use godot::classes::Time;
use godot::prelude::*;
use shared::map::{HEIGHT_STEP_METRES, loose_limits};
use shared::map_edit::{
    Delta, Document, EditError, HeightMode, Key, Kinds, MAX_HEIGHT, Mirror, Problem, SaveReport,
    Severity, Thing,
};
use std::path::Path;
use values::{
    area_of, clip_dict, clip_of, kind_name, level_of, surface_of, thing_from, tiles_of, uids_of,
    vec3_of, world_tile, zone_of,
};

/// The Delta of an edit that changed nothing because it could not.
fn failed(error: &str) -> VarDictionary {
    let squares = VarArray::new();
    vdict! {
        "ok" => false,
        "error" => error,
        "squares" => &squares,
        "zones" => false,
        "backup" => "",
    }
}

fn strings(of: &[String]) -> PackedStringArray {
    of.iter().map(|s| GString::from(s.as_str())).collect()
}

/// `2026-12-22 14:05`, local time.
fn local_time(millis: u64) -> String {
    let time = Time::singleton();
    let minutes_east = time
        .get_time_zone_from_system()
        .get("bias")
        .and_then(|bias| bias.try_to::<i64>().ok())
        .unwrap_or(0);
    let seconds = i64::try_from(millis / 1000).unwrap_or(0);
    let local = seconds.saturating_add(minutes_east.saturating_mul(60));
    let text = time
        .get_datetime_string_from_unix_time_ex(local)
        .use_space(true)
        .done()
        .to_string();
    // Without the seconds.
    text.get(..16).unwrap_or(&text).to_string()
}

fn uid_array(of: impl IntoIterator<Item = u32>) -> PackedInt64Array {
    of.into_iter().map(i64::from).collect()
}

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct MapDocument {
    document: Option<Document>,
    error: String,
    recovery_dir: Option<String>,
    /// The last failure of the recovery journal logged, so that each is logged once.
    journal_error: String,
    base: Base<RefCounted>,
}

impl MapDocument {
    /// The Entry dictionary of a uid, empty if there is none.
    fn entry_dict(document: &Document, uid: u32) -> VarDictionary {
        let Some((_, thing)) = document.get(uid) else {
            return VarDictionary::new();
        };
        let mut out = values::fields_of(&thing);
        out.set("uid", i64::from(uid));
        out
    }

    fn delta_dict(document: &Document, delta: &Delta) -> VarDictionary {
        let squares: VarArray = delta
            .squares
            .iter()
            .map(|square| {
                let added: VarArray = square
                    .added
                    .iter()
                    .map(|&uid| Self::entry_dict(document, uid).to_variant())
                    .collect();
                let removed = uid_array(square.removed.iter().copied());
                vdict! {
                    "square" => vec3_of(square.at),
                    "added" => &added,
                    "removed" => &removed,
                    "ground" => square.ground,
                    "heights" => square.heights,
                    "spawn" => square.spawn,
                }
                .to_variant()
            })
            .collect();
        vdict! {
            "ok" => true,
            "error" => "",
            "squares" => &squares,
            "zones" => delta.zones,
            "backup" => delta.backup.as_str(),
        }
    }

    /// Run an edit and answer its Delta.
    fn edit(
        &mut self,
        edit: impl FnOnce(&mut Document) -> Result<Delta, EditError>,
    ) -> VarDictionary {
        let Some(document) = &mut self.document else {
            return failed("no content folder is open");
        };
        let out = match edit(document) {
            Ok(delta) => Self::delta_dict(document, &delta),
            Err(error) => failed(&error.0),
        };
        self.log_journal();
        out
    }

    /// A journal that cannot be written does not stop the edit, but is not silent.
    fn log_journal(&mut self) {
        let Some(error) = self
            .document
            .as_mut()
            .and_then(Document::take_journal_error)
        else {
            return;
        };
        if error != self.journal_error {
            godot_warn!("unsaved map work is not being kept for recovery: {error}");
            self.journal_error = error;
        }
    }

    fn things(&self, entries: &VarArray) -> Result<Vec<Thing>, EditError> {
        entries
            .iter_shared()
            .map(|entry| thing_from(&entry).map_err(EditError))
            .collect()
    }

    fn save_dict(&self, report: Option<SaveReport>) -> VarDictionary {
        let report = report.unwrap_or_else(|| SaveReport {
            error: "no content folder is open".into(),
            ..SaveReport::default()
        });
        let problems = self.problem_array(&report.problems);
        vdict! {
            "ok" => report.ok,
            "written" => &strings(&report.written),
            "error" => report.error.as_str(),
            "problems" => &problems,
            "conflicts" => &strings(&report.conflicts),
            "backup" => report.backup.as_str(),
        }
    }

    fn problem_array(&self, problems: &[Problem]) -> VarArray {
        problems
            .iter()
            .map(|p| {
                let severity = match p.severity {
                    Severity::Error => "error",
                    Severity::Warning => "warning",
                };
                let (x, y) = p.tile.unwrap_or_default();
                vdict! {
                    "severity" => severity,
                    "code" => p.code,
                    "message" => p.message.as_str(),
                    "square" => vec3_of(p.square.unwrap_or_default()),
                    "tile" => Vector2i::new(x, y),
                    "uid" => p.uid.map_or(0, i64::from),
                }
                .to_variant()
            })
            .collect()
    }
}

#[godot_api]
impl MapDocument {
    /// Take the definitions as they are on disk now, and answer what stopped it, or "".
    #[func]
    fn reread_definitions(&mut self) -> GString {
        let read = self.document.as_mut().map(Document::reread_definitions);
        match read {
            Some(Err(error)) => error.as_str().into(),
            _ => GString::new(),
        }
    }

    #[func]
    fn open(&mut self, content_dir: GString) -> bool {
        match Document::open(Path::new(&content_dir.to_string())) {
            Ok(mut document) => {
                if let Some(dir) = &self.recovery_dir {
                    document.set_recovery_dir(Path::new(dir));
                }
                self.document = Some(document);
                self.error.clear();
                true
            }
            Err(error) => {
                self.document = None;
                self.error = error;
                false
            }
        }
    }

    #[func]
    fn last_error(&self) -> GString {
        self.error.as_str().into()
    }

    #[func]
    fn catalogue(&self) -> VarArray {
        let Some(document) = &self.document else {
            return VarArray::new();
        };
        document
            .catalogue()
            .iter()
            .map(|c| {
                vdict! {
                    "kind" => kind_name(c.kind),
                    "key" => c.key.as_str(),
                    "name" => c.name.as_str(),
                    "category" => c.category.as_str(),
                    "model" => c.model.as_str(),
                    "width" => i64::from(c.width),
                    "length" => i64::from(c.length),
                    "wall" => c.wall,
                    "blocks_walk" => c.blocks_walk,
                    "size" => i64::from(c.size),
                    "examine" => c.examine.as_str(),
                    "options" => &strings(&c.options),
                }
                .to_variant()
            })
            .collect()
    }

    #[func]
    fn squares(&self) -> Array<Vector3i> {
        let mut out = Array::new();
        if let Some(document) = &self.document {
            document.keys().for_each(|key| out.push(vec3_of(key)));
        }
        out
    }

    #[func]
    fn square(&self, square: Vector2i, level: i64) -> VarDictionary {
        let Some(document) = &self.document else {
            return VarDictionary::new();
        };
        let key: Key = (square.x, square.y, level_of(level));
        let Some(found) = document.square(key) else {
            return VarDictionary::new();
        };
        let rows: PackedStringArray = found
            .map
            .rows
            .iter()
            .map(|r| GString::from(r.as_str()))
            .collect();
        let mut objects = VarArray::new();
        let mut npcs = VarArray::new();
        let mut items = VarArray::new();
        for (uid, thing) in found.things() {
            let mut entry = values::fields_of(&thing);
            let (x, y) = thing.tile();
            entry.set("uid", i64::from(uid));
            entry.set("x", i64::from(x));
            entry.set("y", i64::from(y));
            match thing {
                Thing::Object(_) => objects.push(&entry.to_variant()),
                Thing::Npc(n) => {
                    let leash = document
                        .defs()
                        .npcs
                        .get(&n.key)
                        .and_then(|d| d.fight.as_ref())
                        .map_or(0, |f| i64::from(f.leash));
                    entry.set("leash", leash);
                    npcs.push(&entry.to_variant());
                }
                Thing::Item(_) => items.push(&entry.to_variant()),
            }
        }
        vdict! { "rows" => &rows, "objects" => &objects, "npcs" => &npcs, "items" => &items }
    }

    #[func]
    fn heights(&self, square: Vector2i) -> PackedFloat32Array {
        let found = self
            .document
            .as_ref()
            .and_then(|d| d.square((square.x, square.y, 0)));
        found.map_or_else(PackedFloat32Array::new, |s| {
            s.map
                .heights
                .iter()
                .rev()
                .flatten()
                .map(|&h| f32::from(h) * HEIGHT_STEP_METRES)
                .collect()
        })
    }

    #[func]
    fn pick(&self, tile: Vector2i, level: i64) -> PackedInt64Array {
        self.document
            .as_ref()
            .map_or_else(PackedInt64Array::new, |d| {
                uid_array(d.pick((tile.x, tile.y), level_of(level)))
            })
    }

    #[func]
    fn in_rect(&self, rect: Rect2i, level: i64, kinds: PackedStringArray) -> PackedInt64Array {
        let wanted = |name: &str| kinds.is_empty() || kinds.as_slice().iter().any(|k| *k == name);
        let kinds = Kinds {
            objects: wanted("object"),
            npcs: wanted("npc"),
            items: wanted("item"),
        };
        let area = area_of(rect);
        self.document
            .as_ref()
            .map_or_else(PackedInt64Array::new, |d| {
                uid_array(d.in_rect(area, level_of(level), kinds))
            })
    }

    #[func]
    fn entry(&self, uid: i64) -> VarDictionary {
        let found = self.document.as_ref().zip(u32::try_from(uid).ok());
        found.map_or_else(VarDictionary::new, |(d, uid)| Self::entry_dict(d, uid))
    }

    #[func]
    fn footprint(&self, key: GString, tile: Vector2i, rot: i64) -> Array<Vector2i> {
        let mut out = Array::new();
        let Some(document) = &self.document else {
            return out;
        };
        let entry = vdict! { "key" => &key, "tile" => tile, "rot" => rot.rem_euclid(4) };
        let Ok(thing) = thing_from(&entry.to_variant()) else {
            return out;
        };
        let area = thing.tiles(document.defs());
        for dy in 0..area.length {
            for dx in 0..area.width {
                out.push(Vector2i::new(area.x + dx, area.y + dy));
            }
        }
        out
    }

    #[func]
    fn ground_at(&self, tile: Vector2i, level: i64) -> GString {
        let surface = self
            .document
            .as_ref()
            .map_or('.', |d| d.ground_at((tile.x, tile.y), level_of(level)));
        surface.to_string().as_str().into()
    }

    #[func]
    fn corner_height(&self, corner: Vector2i) -> i64 {
        self.document
            .as_ref()
            .map_or(0, |d| i64::from(d.corner_height((corner.x, corner.y))))
    }

    #[func]
    fn loose_limits(&self, key: GString) -> VarDictionary {
        let def = self
            .document
            .as_ref()
            .and_then(|d| d.defs().objects.get(&key.to_string()));
        def.map_or_else(VarDictionary::new, |def| {
            let limits = loose_limits(def);
            vdict! {
                "nudge" => i64::from(limits.nudge),
                "yaw" => i64::from(limits.yaw),
                "scale_min" => i64::from(limits.scale_min),
                "scale_max" => i64::from(limits.scale_max),
            }
        })
    }

    #[func]
    fn check_place(&self, entries: VarArray) -> VarArray {
        let Some(document) = &self.document else {
            return VarArray::new();
        };
        let read: Vec<Result<Thing, String>> =
            entries.iter_shared().map(|e| thing_from(&e)).collect();
        let good: Vec<Thing> = read.iter().filter_map(|r| r.clone().ok()).collect();
        let mut checked = document.check_place(&good).into_iter();
        read.iter()
            .map(|r| {
                let why = match r {
                    Ok(_) => checked.next().unwrap_or_default(),
                    Err(error) => error.clone(),
                };
                GString::from(why.as_str()).to_variant()
            })
            .collect()
    }

    #[func]
    fn mirrored(&self, entries: VarArray) -> VarArray {
        let Some(document) = &self.document else {
            return VarArray::new();
        };
        entries
            .iter_shared()
            .filter_map(|e| thing_from(&e).ok())
            .flat_map(|thing| document.mirror().twins(&thing, document.defs()))
            .map(|twin| values::fields_of(&twin).to_variant())
            .collect()
    }

    #[func]
    fn set_mirror(&mut self, axes: i64, axis2: Vector2i) {
        if let Some(document) = &mut self.document {
            document.set_mirror(Mirror {
                east_west: axes & 1 != 0,
                north_south: axes & 2 != 0,
                axis2: (axis2.x, axis2.y),
            });
        }
    }

    #[func]
    fn begin(&mut self, label: GString) {
        if let Some(document) = &mut self.document {
            document.begin(&label.to_string());
        }
    }

    #[func]
    fn commit(&mut self) {
        if let Some(document) = &mut self.document {
            document.commit();
        }
        self.log_journal();
    }

    #[func]
    fn cancel(&mut self) -> VarDictionary {
        self.edit(|d| Ok(d.cancel()))
    }

    #[func]
    fn place(&mut self, entries: VarArray) -> VarDictionary {
        let things = self.things(&entries);
        self.edit(|d| d.place(&things?))
    }

    #[func]
    fn erase(&mut self, uids: PackedInt64Array) -> VarDictionary {
        self.edit(|d| d.erase(&uids_of(&uids)))
    }

    #[func]
    fn move_by(&mut self, uids: PackedInt64Array, by: Vector2i, level_by: i64) -> VarDictionary {
        self.edit(|d| d.move_by(&uids_of(&uids), (by.x, by.y), level_of(level_by)))
    }

    #[func]
    fn rotate(&mut self, uids: PackedInt64Array, turns: i64, pivot2: Vector2i) -> VarDictionary {
        let turns = i32::try_from(turns.rem_euclid(4)).unwrap_or(0);
        self.edit(|d| d.rotate(&uids_of(&uids), turns, (pivot2.x, pivot2.y)))
    }

    #[func]
    fn set_fields(&mut self, uid: i64, fields: VarDictionary) -> VarDictionary {
        let read = values::edit_fields(&fields).map_err(EditError);
        let uid = u32::try_from(uid).unwrap_or(0);
        self.edit(|d| d.set_fields(uid, &read?))
    }

    #[func]
    fn paint_ground(
        &mut self,
        tiles: Array<Vector2i>,
        level: i64,
        surface: GString,
    ) -> VarDictionary {
        let surface = surface_of(&surface).map_err(EditError);
        self.edit(|d| d.paint_ground(&tiles_of(&tiles), level_of(level), surface?))
    }

    #[func]
    fn fill_ground(&mut self, tile: Vector2i, level: i64, surface: GString) -> VarDictionary {
        let surface = surface_of(&surface).map_err(EditError);
        self.edit(|d| d.fill_ground((tile.x, tile.y), level_of(level), surface?))
    }

    #[func]
    fn paint_height(
        &mut self,
        corners: Array<Vector2i>,
        mode: GString,
        amount: i64,
    ) -> VarDictionary {
        let mode = match mode.to_string().as_str() {
            "add" => Ok(HeightMode::Add),
            "set" => Ok(HeightMode::Set),
            "smooth" => Ok(HeightMode::Smooth),
            other => Err(EditError(format!("there is no height mode {other:?}"))),
        };
        let limit = i64::from(MAX_HEIGHT);
        let amount = i16::try_from(amount.clamp(-2 * limit, 2 * limit)).unwrap_or(0);
        self.edit(|d| d.paint_height(&tiles_of(&corners), mode?, amount))
    }

    #[func]
    fn wall_line(
        &mut self,
        key: GString,
        from: Vector2i,
        to: Vector2i,
        level: i64,
    ) -> VarDictionary {
        self.edit(|d| {
            d.wall_line(
                &key.to_string(),
                (from.x, from.y),
                (to.x, to.y),
                level_of(level),
            )
        })
    }

    #[func]
    fn wall_room(&mut self, key: GString, rect: Rect2i, level: i64) -> VarDictionary {
        self.edit(|d| d.wall_room(&key.to_string(), area_of(rect), level_of(level)))
    }

    #[func]
    fn set_spawn(&mut self, tile: Vector2i) -> VarDictionary {
        self.edit(|d| d.set_spawn((tile.x, tile.y)))
    }

    #[func]
    fn create_square(&mut self, square: Vector2i, level: i64) -> VarDictionary {
        self.edit(|d| d.create_square((square.x, square.y), level_of(level)))
    }

    #[func]
    fn copy(
        &self,
        uids: PackedInt64Array,
        rect: Rect2i,
        level: i64,
        with_ground: bool,
    ) -> VarDictionary {
        self.document.as_ref().map_or_else(VarDictionary::new, |d| {
            let clip = d.copy(&uids_of(&uids), area_of(rect), level_of(level), with_ground);
            if clip.things.is_empty() && clip.ground.is_empty() {
                VarDictionary::new()
            } else {
                clip_dict(&clip)
            }
        })
    }

    #[func]
    fn clip_entries(&self, clip: VarDictionary, at: Vector2i, level: i64, turns: i64) -> VarArray {
        let (Some(document), Ok(clip)) = (&self.document, clip_of(&clip)) else {
            return VarArray::new();
        };
        let turns = i32::try_from(turns.rem_euclid(4)).unwrap_or(0);
        document
            .clip_entries(&clip, (at.x, at.y), level_of(level), turns)
            .iter()
            .map(|thing| values::fields_of(thing).to_variant())
            .collect()
    }

    #[func]
    fn stamp(
        &mut self,
        clip: VarDictionary,
        at: Vector2i,
        level: i64,
        turns: i64,
    ) -> VarDictionary {
        let clip = clip_of(&clip).map_err(EditError);
        let turns = i32::try_from(turns.rem_euclid(4)).unwrap_or(0);
        self.edit(|d| d.stamp(&clip?, (at.x, at.y), level_of(level), turns))
    }

    #[func]
    fn undo(&mut self) -> VarDictionary {
        self.edit(|d| Ok(d.undo()))
    }

    #[func]
    fn redo(&mut self) -> VarDictionary {
        self.edit(|d| Ok(d.redo()))
    }

    #[func]
    fn undo_label(&self) -> GString {
        self.document
            .as_ref()
            .map_or_else(GString::new, |d| d.undo_label().into())
    }

    #[func]
    fn redo_label(&self) -> GString {
        self.document
            .as_ref()
            .map_or_else(GString::new, |d| d.redo_label().into())
    }

    #[func]
    fn problems(&mut self) -> VarArray {
        let problems = self.document.as_mut().map(Document::problems);
        self.problem_array(&problems.unwrap_or_default())
    }

    #[func]
    fn dirty(&self) -> Array<Vector3i> {
        let mut out = Array::new();
        if let Some(document) = &self.document {
            document
                .dirty()
                .into_iter()
                .for_each(|k| out.push(vec3_of(k)));
        }
        out
    }

    #[func]
    fn changed_on_disk(&self) -> Array<Vector3i> {
        let mut out = Array::new();
        if let Some(document) = &self.document {
            document
                .changed_on_disk()
                .into_iter()
                .for_each(|k| out.push(vec3_of(k)));
        }
        out
    }

    #[func]
    fn reload_from_disk(&mut self, squares: Array<Vector3i>) -> VarDictionary {
        let keys: Vec<Key> = squares
            .iter_shared()
            .map(|s| (s.x, s.y, level_of(i64::from(s.z))))
            .collect();
        self.edit(|d| d.reload_from_disk(&keys).map_err(EditError))
    }

    /// Whether the zones differ from disk; `dirty` names only squares.
    #[func]
    fn zones_dirty(&self) -> bool {
        self.document.as_ref().is_some_and(Document::zones_dirty)
    }

    /// Everything back to what is on disk, having kept a copy.
    #[func]
    fn discard_changes(&mut self) -> VarDictionary {
        self.edit(|d| d.discard_changes().map_err(EditError))
    }

    #[func]
    fn save(&mut self, force: bool) -> VarDictionary {
        let report = self.document.as_mut().map(|d| d.save(force));
        self.log_journal();
        self.save_dict(report)
    }

    #[func]
    fn save_over(&mut self) -> VarDictionary {
        let report = self.document.as_mut().map(Document::save_over);
        self.log_journal();
        self.save_dict(report)
    }

    /// The vars something may appear by: those the client is told of.
    #[func]
    fn vars(&self) -> PackedStringArray {
        self.document
            .as_ref()
            .map_or_else(PackedStringArray::new, |d| {
                d.defs()
                    .vars
                    .iter()
                    .filter(|(_, var)| var.sync)
                    .map(|(key, _)| GString::from(key.as_str()))
                    .collect()
            })
    }

    #[func]
    fn reflect(&mut self, uids: PackedInt64Array) -> VarDictionary {
        self.edit(|d| d.reflect(&uids_of(&uids)))
    }

    #[func]
    fn twins(&self, uids: PackedInt64Array) -> PackedInt64Array {
        self.document
            .as_ref()
            .map_or_else(PackedInt64Array::new, |d| {
                uid_array(d.twins(&uids_of(&uids)))
            })
    }

    #[func]
    fn replace_key(&mut self, from: GString, to: GString, uids: PackedInt64Array) -> VarDictionary {
        self.edit(|d| d.replace_key(&from.to_string(), &to.to_string(), &uids_of(&uids)))
    }

    #[func]
    fn create_region(&mut self, squares: Rect2i, level: i64, surface: GString) -> VarDictionary {
        let surface = surface_of(&surface).map_err(EditError);
        self.edit(|d| d.create_region(area_of(squares), level_of(level), surface?))
    }

    #[func]
    fn zones(&self) -> VarArray {
        let Some(document) = &self.document else {
            return VarArray::new();
        };
        document
            .zones()
            .zones
            .iter()
            .map(|(_, zone)| {
                let (min, max) = (world_tile(zone.min), world_tile(zone.max));
                // `max` is the last tile inside; a Rect2i ends one past it.
                let rect = Rect2i::new(min, max - min + Vector2i::ONE);
                vdict! { "kind" => "safe", "rect" => rect }.to_variant()
            })
            .collect()
    }

    #[func]
    fn set_zone(&mut self, index: i64, zone: VarDictionary) -> VarDictionary {
        let zone = zone_of(&zone).map_err(EditError);
        // -1 adds.
        let index = usize::try_from(index).ok();
        self.edit(|d| d.set_zone(index, zone?))
    }

    #[func]
    fn set_recovery_dir(&mut self, path: GString) {
        let path = path.to_string();
        if let Some(document) = &mut self.document {
            document.set_recovery_dir(Path::new(&path));
        }
        self.recovery_dir = Some(path);
    }

    #[func]
    fn recovery(&self) -> VarDictionary {
        let Some(found) = self.document.as_ref().and_then(Document::recovery) else {
            return VarDictionary::new();
        };
        let mut squares: Array<Vector3i> = Array::new();
        found.squares.iter().for_each(|&k| squares.push(vec3_of(k)));
        vdict! {
            "when" => local_time(found.when).as_str(),
            "squares" => &squares,
            "stale" => found.stale,
        }
    }

    #[func]
    fn recover(&mut self) -> VarDictionary {
        self.edit(|d| d.recover().map_err(EditError))
    }

    #[func]
    fn discard_recovery(&mut self) {
        if let Some(document) = &mut self.document {
            document.discard_recovery();
        }
        self.log_journal();
    }
}
