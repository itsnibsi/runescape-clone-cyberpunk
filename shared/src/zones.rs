//! Zones: rectangles of tiles with a rule, read from `content/zones.toml`. A safe zone heals fast and allows no fighting.
//! They are not named to the player; the game shows nothing but their effect.

use crate::coords::TileCoord;
use serde::Deserialize;
use std::path::Path;

pub const ZONES_FILE: &str = "zones.toml";

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ZoneKind {
    Safe,
}

/// Tiles `min..=max` on every plane.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub kind: ZoneKind,
    pub min: [i32; 2],
    pub max: [i32; 2],
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ZoneFile {
    #[serde(default)]
    zone: Vec<Zone>,
}

/// The JSON Schema of `zones.toml`.
#[cfg(feature = "schema")]
pub fn schema() -> schemars::Schema {
    let settings = schemars::generate::SchemaSettings::draft07();
    settings.into_generator().into_root_schema_for::<ZoneFile>()
}

impl Zone {
    pub fn contains(&self, at: TileCoord) -> bool {
        (self.min[0]..=self.max[0]).contains(&at.x) && (self.min[1]..=self.max[1]).contains(&at.y)
    }
}

/// True when `at` lies in a safe zone.
pub fn is_safe(zones: &[Zone], at: TileCoord) -> bool {
    zones
        .iter()
        .any(|z| z.kind == ZoneKind::Safe && z.contains(at))
}

pub fn parse(text: &str) -> Result<Vec<Zone>, String> {
    let file: ZoneFile = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    for z in &file.zone {
        if z.min[0] > z.max[0] || z.min[1] > z.max[1] {
            return Err(format!("zone {:?}..{:?} is empty", z.min, z.max));
        }
    }
    Ok(file.zone)
}

/// `root/zones.toml`; no file means no zones.
pub fn load(root: &Path) -> Result<Vec<Zone>, String> {
    match std::fs::read_to_string(root.join(ZONES_FILE)) {
        Ok(text) => parse(&text).map_err(|e| format!("{ZONES_FILE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{ZONES_FILE}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zone_holds_its_edges_and_nothing_beyond() {
        let zones = parse("[[zone]]\nkind = \"safe\"\nmin = [10, 10]\nmax = [20, 12]\n").unwrap();
        assert!(is_safe(&zones, TileCoord::new(10, 10, 0)));
        assert!(is_safe(&zones, TileCoord::new(20, 12, 0)));
        assert!(!is_safe(&zones, TileCoord::new(21, 12, 0)));
        assert!(!is_safe(&zones, TileCoord::new(15, 13, 0)));
    }

    #[test]
    fn broken_zones_are_refused() {
        assert!(parse("[[zone]]\nkind = \"safe\"\nmin = [5, 5]\nmax = [4, 9]\n").is_err());
        assert!(parse("[[zone]]\nkind = \"lava\"\nmin = [1, 1]\nmax = [2, 2]\n").is_err());
        assert!(parse("").unwrap().is_empty());
    }
}
