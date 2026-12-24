//! Instances: places each group has a copy of its own of, read from `content/instances.toml`. Their creatures are placed on
//! the maps like any others and stand only in the copies (`server/src/world/copies.rs`).

use crate::coords::TileCoord;
use serde::Deserialize;
use std::path::Path;

pub const INSTANCES_FILE: &str = "instances.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InstanceFile {
    #[serde(default)]
    instance: Vec<Instance>,
}

/// One place.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Instance {
    /// What scripts call it.
    pub key: String,
    /// Its tiles, `min..=max`, on one level.
    pub min: [i32; 2],
    pub max: [i32; 2],
    #[serde(default)]
    pub level: i16,
    /// Where whoever goes in stands.
    pub entry: [i32; 2],
    /// Where whoever goes out stands, outside it: x, y and level. A character saved inside begins here.
    pub door: (i32, i32, i16),
    /// The most people in one copy.
    pub most: u8,
}

impl Instance {
    pub fn contains(&self, at: TileCoord) -> bool {
        let at = at.real();
        at.plane == self.level
            && (self.min[0]..=self.max[0]).contains(&at.x)
            && (self.min[1]..=self.max[1]).contains(&at.y)
    }

    pub fn inside(&self) -> TileCoord {
        TileCoord::new(self.entry[0], self.entry[1], self.level)
    }

    pub fn outside(&self) -> TileCoord {
        TileCoord::new(self.door.0, self.door.1, self.door.2)
    }
}

pub fn parse(text: &str) -> Result<Vec<Instance>, String> {
    let file: InstanceFile =
        toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    let all = file.instance;
    for (i, one) in all.iter().enumerate() {
        let wrong = if !one.contains(one.inside()) {
            "its entry is not in it"
        } else if all.iter().any(|other| other.contains(one.outside())) {
            "its door is in an instance"
        } else if one.most == 0 {
            "nobody could go in"
        } else if all[..i].iter().any(|other| other.key == one.key) {
            "there are two of that name"
        } else {
            continue;
        };
        return Err(format!("{}: {wrong}", one.key));
    }
    Ok(all)
}

/// `root/instances.toml`; no file means no instances.
pub fn load(root: &Path) -> Result<Vec<Instance>, String> {
    match std::fs::read_to_string(root.join(INSTANCES_FILE)) {
        Ok(text) => parse(&text).map_err(|e| format!("{INSTANCES_FILE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{INSTANCES_FILE}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(entry: &str, door: &str) -> String {
        format!(
            "[[instance]]\nkey = \"a\"\nmin = [0, 0]\nmax = [9, 9]\nentry = {entry}\ndoor = {door}\nmost = 5\n"
        )
    }

    #[test]
    fn one_is_entered_inside_and_left_outside() {
        let good = parse(&text("[1, 1]", "[1, -1, 0]")).unwrap();
        assert!(good[0].contains(TileCoord::new(9, 9, 0).in_copy(3)));
        assert!(!good[0].contains(TileCoord::new(9, 9, 1)));
        assert!(parse("").unwrap().is_empty());
        for (entry, door) in [("[1, 10]", "[1, -1, 0]"), ("[1, 1]", "[1, 1, 0]")] {
            assert!(parse(&text(entry, door)).is_err());
        }
        assert!(parse(&text("[1, 1]", "[1, -1, 0]").repeat(2)).is_err());
    }
}
