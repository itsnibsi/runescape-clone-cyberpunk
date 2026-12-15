//! Named places (`content/anchors.toml`): where `::tele`, `--at=`, benchmarks and scenarios send someone.
//! The file is built into the binary, so the server, the client library, the tools and the tests all see one list.

use crate::coords::TileCoord;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

/// The authored file, as written.
pub const SOURCE: &str = include_str!("../../content/anchors.toml");

/// One named place.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// `anchor.<region>.<place>`.
    pub key: String,
    /// The short name typed in chat (`::tele junction`), if it has one.
    #[serde(default)]
    pub alias: Option<String>,
    pub x: i32,
    pub y: i32,
    /// 0 is the ground; below ground is negative.
    #[serde(default)]
    pub level: i16,
    /// Deliberately not joined to the rest of the world (the arena), so World Doctor does not look for a path to it.
    #[serde(default)]
    pub isolated: bool,
    pub note: String,
}

impl Anchor {
    pub fn tile(&self) -> TileCoord {
        TileCoord::new(self.x, self.y, self.level)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    anchor: Vec<Anchor>,
}

/// Parse an anchors file. Keys and aliases must be unique and well formed.
pub fn parse(text: &str) -> Result<Vec<Anchor>, String> {
    let file: File = toml::from_str(text).map_err(|e| format!("anchors.toml: {e}"))?;
    let mut keys = HashSet::new();
    let mut names = HashSet::new();
    for a in &file.anchor {
        let parts: Vec<&str> = a.key.split('.').collect();
        let word = |s: &&str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        };
        if parts.len() != 3 || parts[0] != "anchor" || !parts[1..].iter().all(word) {
            return Err(format!("{}: a key is anchor.<region>.<place>", a.key));
        }
        if !keys.insert(a.key.as_str()) {
            return Err(format!("{}: listed twice", a.key));
        }
        if let Some(alias) = &a.alias
            && (!word(&alias.as_str()) || !names.insert(alias.as_str()))
        {
            return Err(format!(
                "{}: alias {alias} is malformed or used twice",
                a.key
            ));
        }
    }
    Ok(file.anchor)
}

/// Every anchor, parsed once. The built-in file is checked by a test and by `content-check`, so a broken one cannot ship.
pub fn all() -> &'static [Anchor] {
    static ALL: OnceLock<Vec<Anchor>> = OnceLock::new();
    ALL.get_or_init(|| parse(SOURCE).unwrap_or_default())
}

/// An anchor by full key (`anchor.junction.bank`), by alias (`junction`) or by `region.place` (`junction.bank`).
pub fn find(name: &str) -> Option<&'static Anchor> {
    all().iter().find(|a| {
        a.key == name
            || a.alias.as_deref() == Some(name)
            || a.key.strip_prefix("anchor.") == Some(name)
    })
}

/// The short names, for the help window's buttons: aliases first as authored, then the rest by key.
pub fn names() -> Vec<&'static str> {
    all()
        .iter()
        .map(|a| a.alias.as_deref().unwrap_or(&a.key["anchor.".len()..]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_file_parses_and_is_not_empty() {
        assert!(parse(SOURCE).is_ok(), "{:?}", parse(SOURCE).err());
        assert!(all().len() >= 11);
    }

    #[test]
    fn a_name_finds_an_anchor_three_ways() {
        let by_alias = find("junction").unwrap();
        assert_eq!(find("anchor.junction.start"), Some(by_alias));
        assert_eq!(find("junction.start"), Some(by_alias));
        assert_eq!(find("nowhere"), None);
    }

    #[test]
    fn the_old_places_are_all_still_there() {
        for (name, x, y, level) in [
            ("junction", 32, 32, 0),
            ("hill", 28, 73, 0),
            ("pit", 6, 36, 0),
            ("salvage", 20, 17, 0),
            ("canal", 40, 13, 0),
            ("dog", 56, 53, 0),
            ("cokeworks", 280, 45, 0),
            ("highway", 345, 30, 0),
            ("acres", 473, 22, 0),
            ("railyard", 207, 52, -1),
            ("arena", 32, 544, 0),
        ] {
            assert_eq!(
                find(name).unwrap().tile(),
                TileCoord::new(x, y, level),
                "{name}"
            );
        }
    }

    #[test]
    fn bad_files_are_refused() {
        let one =
            |extra: &str| format!("[[anchor]]\nkey = \"{extra}\"\nx = 1\ny = 1\nnote = \"n\"\n");
        assert!(parse(&one("junction")).is_err());
        assert!(parse(&one("anchor.Junction.x")).is_err());
        let twice = format!("{}{}", one("anchor.a.b"), one("anchor.a.b"));
        assert!(parse(&twice).is_err());
        let alias = "[[anchor]]\nkey = \"anchor.a.b\"\nalias = \"x\"\nx = 1\ny = 1\nnote = \"n\"\n\
                     [[anchor]]\nkey = \"anchor.a.c\"\nalias = \"x\"\nx = 1\ny = 1\nnote = \"n\"\n";
        assert!(parse(alias).is_err());
    }
}
