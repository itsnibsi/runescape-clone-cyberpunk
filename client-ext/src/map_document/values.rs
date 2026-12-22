//! Between the dictionaries of the editor's scripts and the document's values. Whole-number floats are accepted where
//! an int is meant: JSON has no other numbers.

use godot::prelude::*;
use shared::map::{EntryKind, ItemSpawn, NpcSpawn, Placement};
use shared::map_edit::{Fields, Key, Thing};

pub(super) fn kind_name(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Object => "object",
        EntryKind::Npc => "npc",
        EntryKind::Item => "item",
    }
}

pub(super) fn int(value: &Variant) -> Option<i64> {
    if let Ok(number) = value.try_to::<i64>() {
        return Some(number);
    }
    let number = value.try_to::<f64>().ok()?;
    if number.fract() != 0.0 || number.abs() > f64::from(i32::MAX) {
        return None;
    }
    #[expect(clippy::cast_possible_truncation, reason = "a whole number within i32")]
    let number = number as i64;
    Some(number)
}

/// A number that fits `T`, or why not.
fn number<T: TryFrom<i64>>(value: &Variant, what: &str) -> Result<T, String> {
    int(value)
        .and_then(|n| T::try_from(n).ok())
        .ok_or_else(|| format!("{what} must be a whole number in range, not {value}"))
}

/// A tile or offset: a `Vector2i`, a whole `Vector2`, or two numbers in an array.
pub(super) fn vec2_of(value: &Variant, what: &str) -> Result<(i32, i32), String> {
    if let Ok(v) = value.try_to::<Vector2i>() {
        return Ok((v.x, v.y));
    }
    if let Ok(v) = value.try_to::<Vector2>() {
        let x = number(&f64::from(v.x).to_variant(), what)?;
        return Ok((x, number(&f64::from(v.y).to_variant(), what)?));
    }
    let pair = value
        .try_to::<VarArray>()
        .ok()
        .filter(|a| a.len() == 2)
        .ok_or_else(|| format!("{what} must be a Vector2i, not {value}"))?;
    Ok((number(&pair.at(0), what)?, number(&pair.at(1), what)?))
}

fn stops_of(value: &Variant) -> Result<Vec<(i32, i32)>, String> {
    let list = value
        .try_to::<VarArray>()
        .or_else(|_| {
            value
                .try_to::<Array<Vector2i>>()
                .map(|a| a.iter_shared().map(|v| v.to_variant()).collect())
        })
        .map_err(|_| "route must be an array of tiles".to_string())?;
    list.iter_shared()
        .map(|stop| vec2_of(&stop, "a route stop"))
        .collect()
}

pub(super) fn level_of(level: i64) -> i16 {
    // Out of range reads as a level that nothing is on.
    i16::try_from(level).unwrap_or(i16::MIN)
}

pub(super) fn uids_of(uids: &PackedInt64Array) -> Vec<u32> {
    uids.as_slice()
        .iter()
        .filter_map(|&uid| u32::try_from(uid).ok())
        .collect()
}

pub(super) fn vec3_of((sx, sy, level): Key) -> Vector3i {
    Vector3i::new(sx, sy, i32::from(level))
}

pub(super) fn world_tile([x, y]: [i32; 2]) -> Vector2i {
    Vector2i::new(x, y)
}

/// An entry without its uid.
pub(super) fn fields_of(thing: &Thing) -> VarDictionary {
    let (x, y) = thing.tile();
    let mut out = vdict! {
        "kind" => kind_name(thing.kind()),
        "key" => thing.key(),
        "level" => i64::from(thing.level()),
        "tile" => Vector2i::new(x, y),
    };
    match thing {
        Thing::Object(o) => {
            out.set("rot", i64::from(o.rot));
            let nudge = Vector2i::new(i32::from(o.nudge.0), i32::from(o.nudge.1));
            out.set("nudge", nudge);
            out.set("yaw", i64::from(o.yaw));
            out.set("scale", i64::from(o.scale));
        }
        Thing::Npc(n) => {
            out.set("wander", i64::from(n.wander));
            let route: Array<Vector2i> =
                n.route.iter().map(|&(x, y)| Vector2i::new(x, y)).collect();
            out.set("route", &route);
        }
        Thing::Item(_) => {}
    }
    out
}

/// The fields an Entry dictionary asks for. `strict` refuses names it does not know.
fn read_fields(dict: &VarDictionary, strict: bool) -> Result<Fields, String> {
    let mut out = Fields::default();
    for (name, value) in dict.iter_shared() {
        let name = name.to_string();
        match name.as_str() {
            "key" => out.key = Some(value.to_string()),
            "tile" => out.tile = Some(vec2_of(&value, "tile")?),
            "level" => out.level = Some(number(&value, "level")?),
            "rot" => out.rot = Some(number(&value, "rot")?),
            "nudge" => {
                let (x, y) = vec2_of(&value, "nudge")?;
                let narrow = |n: i32| i16::try_from(n).map_err(|_| "nudge is out of range");
                out.nudge = Some((narrow(x)?, narrow(y)?));
            }
            "yaw" => out.yaw = Some(number(&value, "yaw")?),
            "scale" => out.scale = Some(number(&value, "scale")?),
            "wander" => out.wander = Some(number(&value, "wander")?),
            "route" => out.route = Some(stops_of(&value)?),
            _ if strict => return Err(format!("there is no field {name:?}")),
            _ => {}
        }
    }
    Ok(out)
}

pub(super) fn edit_fields(dict: &VarDictionary) -> Result<Fields, String> {
    read_fields(dict, true)
}

/// A new entry: `key` and `tile` (or `x` and `y`) are needed; the rest defaults. The kind is the key's.
pub(super) fn thing_from(value: &Variant) -> Result<Thing, String> {
    let dict = value
        .try_to::<VarDictionary>()
        .map_err(|_| "an entry must be a Dictionary".to_string())?;
    let mut fields = read_fields(&dict, false)?;
    let key = fields.key.take().ok_or("an entry needs a key")?;
    let (x, y) = match (fields.tile, dict.get("x"), dict.get("y")) {
        (Some(tile), ..) => tile,
        (None, Some(x), Some(y)) => (number(&x, "x")?, number(&y, "y")?),
        _ => return Err("an entry needs a tile".into()),
    };
    let plane = fields.level.unwrap_or(0);
    Ok(match key.split_once('.').map(|(kind, _)| kind) {
        Some("npc") => Thing::Npc(NpcSpawn {
            key,
            x,
            y,
            wander: fields.wander.unwrap_or(0),
            route: fields.route.unwrap_or_default(),
            plane,
        }),
        Some("item") => Thing::Item(ItemSpawn { key, x, y, plane }),
        _ => Thing::Object(Placement {
            key,
            x,
            y,
            rot: fields.rot.unwrap_or(0),
            nudge: fields.nudge.unwrap_or((0, 0)),
            yaw: fields.yaw.unwrap_or(0),
            scale: fields.scale.unwrap_or(100),
            plane,
        }),
    })
}
