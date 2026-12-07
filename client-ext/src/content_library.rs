//! The object catalogue and map squares for GDScript, read through the same `shared` loaders as the server. Used by
//! the game to build the world and by the map tools in the editor.

use godot::prelude::*;
use shared::content::{ContentError, Defs, ObjectShape, load_defs};
use shared::map::{MapSquare, load_maps, read_squares};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct ContentLibrary {
    base: Base<RefCounted>,
    defs: Defs,
    squares: BTreeMap<(i32, i32), MapSquare>,
    last_error: String,
}

/// The fingerprint a server using this content folder would send.
pub fn map_fingerprint(root: &Path) -> Result<u64, String> {
    let defs = load_defs(root).map_err(|e| describe(&e))?;
    load_maps(root, &defs)
        .map(|map| map.fingerprint)
        .map_err(|e| describe(&e))
}

fn describe(errors: &[ContentError]) -> String {
    let first = errors.first().map(ToString::to_string).unwrap_or_default();
    match errors.len() {
        0 | 1 => first,
        n => format!("{first} (and {} more; run content-check)", n - 1),
    }
}

#[godot_api]
impl ContentLibrary {
    /// Read the definitions under `path`. Returns `false` and sets `last_error()` if they are broken.
    #[func]
    fn load(&mut self, path: GString) -> bool {
        self.last_error.clear();
        self.squares.clear();
        match load_defs(Path::new(&path.to_string())) {
            Ok(defs) => {
                self.defs = defs;
                true
            }
            Err(e) => {
                self.defs = Defs::default();
                self.last_error = describe(&e);
                false
            }
        }
    }

    /// Read the map squares under `path`. Separate from `load`: the editor needs the catalogue before any export.
    #[func]
    fn load_squares(&mut self, path: GString) -> bool {
        match read_squares(Path::new(&path.to_string())) {
            Ok(squares) => {
                self.squares = squares.into_iter().map(|s| (s.square, s)).collect();
                true
            }
            Err(e) => {
                self.squares.clear();
                self.last_error = describe(&e);
                false
            }
        }
    }

    #[func]
    fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
    }

    #[func]
    fn object_keys(&self) -> PackedStringArray {
        self.defs
            .objects
            .keys()
            .map(|key| GString::from(key.as_str()))
            .collect()
    }

    /// `{key, name, model, category, width, length, wall}`, or an empty dictionary for an unknown key. Scenery has an
    /// empty name.
    #[func]
    fn object(&self, key: GString) -> VarDictionary {
        let key = key.to_string();
        let Some(def) = self.defs.objects.get(&key) else {
            return VarDictionary::new();
        };
        vdict! {
            "key" => key.as_str(),
            "name" => def.name.as_deref().unwrap_or_default(),
            "model" => def.model.as_str(),
            "category" => def.category.as_str(),
            "width" => i64::from(def.width),
            "length" => i64::from(def.length),
            "wall" => def.shape == ObjectShape::Wall,
        }
    }

    /// `{rows: PackedStringArray (north first), objects: [{key, x, y, rot}]}`, or empty if there is no such square.
    #[func]
    fn square(&self, square: Vector2i) -> VarDictionary {
        let Some(map) = self.squares.get(&(square.x, square.y)) else {
            return VarDictionary::new();
        };
        let rows: PackedStringArray = map.rows.iter().map(|r| GString::from(r.as_str())).collect();
        let mut objects: Array<VarDictionary> = Array::new();
        for o in &map.objects {
            objects.push(&vdict! {
                "key" => o.key.as_str(),
                "x" => i64::from(o.x),
                "y" => i64::from(o.y),
                "rot" => i64::from(o.rot),
            });
        }
        vdict! { "rows" => &rows, "objects" => &objects }
    }
}
