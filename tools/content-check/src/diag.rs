//! One problem found by the checker, with a stable code. The code list is in `docs/design/content.md`.

use serde_json::{Value, json};
use shared::content::{ContentError, ErrorKind};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

/// What sort of problem. Each has one code that never changes meaning; add new ones at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Syntax,
    Definition,
    Key,
    Reference,
    Map,
    Lock,
    Script,
    Typings,
    Assets,
    Models,
    Schema,
    Cycle,
    World,
    Climb,
}

impl Category {
    pub fn code(self) -> &'static str {
        match self {
            Category::Syntax => "LN-CONTENT-001",
            Category::Definition => "LN-CONTENT-004",
            Category::Key => "LN-CONTENT-003",
            Category::Reference => "LN-CONTENT-005",
            Category::Map => "LN-CONTENT-006",
            Category::Lock => "LN-CONTENT-007",
            Category::Script => "LN-CONTENT-008",
            Category::Typings => "LN-CONTENT-009",
            Category::Assets => "LN-CONTENT-010",
            Category::Models => "LN-CONTENT-011",
            Category::Schema => "LN-CONTENT-012",
            Category::Cycle => "LN-CONTENT-013",
            Category::World => "LN-CONTENT-014",
            Category::Climb => "LN-WORLD-001",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Category::Syntax => "syntax",
            Category::Definition => "definition",
            Category::Key => "key",
            Category::Reference => "reference",
            Category::Map => "map",
            Category::Lock => "lock",
            Category::Script => "script",
            Category::Typings => "typings",
            Category::Assets => "assets",
            Category::Models => "models",
            Category::Schema => "schema",
            Category::Cycle => "cycle",
            Category::World => "world",
            Category::Climb => "climb",
        }
    }

    /// What to do about it, in one line.
    pub fn action(self) -> &'static str {
        match self {
            Category::Schema => {
                "Run `cargo run -p content-check -- --write` to regenerate the schemas."
            }
            Category::Syntax => "Fix the TOML syntax at the line shown.",
            Category::Definition => {
                "Fix the field named; docs/guides/ has a worked example of each kind."
            }
            Category::Key => "Use a lowercase key (letters, digits, _) and define it only once.",
            Category::Reference => "Define the missing thing, or point at one that exists.",
            Category::Map => {
                "Fix the entry in the map file named (edited by hand, see docs/design/maps.md)."
            }
            Category::Lock => {
                "Run `cargo run -p content-check -- --write` (new keys), or --rename / --retire."
            }
            Category::Script => {
                "Edit that line; docs/design/scripting.md lists what a script can call."
            }
            Category::Typings => "Run `cargo run -p content-check -- --write`.",
            Category::Assets => {
                "List the file in THIRD_PARTY.md, or remove the entry (docs/design/assets.md)."
            }
            Category::World => {
                "Move it in the map file named, or open a way to it there (docs/design/maps.md)."
            }
            Category::Climb => {
                "Clear the landing tile (in front of a ladder, past the top of stairs) in the map file, or fix the pair."
            }
            Category::Cycle => "Break the loop: an item cannot be made, even in part, from itself.",
            Category::Models => {
                "Add the file under client/, or point `model` at one that exists (icons: docs/guides/item.md)."
            }
        }
    }
}

impl From<ErrorKind> for Category {
    fn from(kind: ErrorKind) -> Self {
        match kind {
            ErrorKind::Syntax => Category::Syntax,
            ErrorKind::Definition => Category::Definition,
            ErrorKind::Key => Category::Key,
            ErrorKind::Reference => Category::Reference,
            ErrorKind::Map => Category::Map,
            ErrorKind::Lock => Category::Lock,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub category: Category,
    pub file: Option<String>,
    pub key: Option<String>,
    pub line: Option<u32>,
    /// A tile in the world it is about, `(x, y, level)`, so an editor can go there.
    pub tile: Option<(i32, i32, i16)>,
    pub message: String,
}

impl Diagnostic {
    pub fn new(category: Category, message: impl Into<String>) -> Self {
        Diagnostic {
            category,
            file: None,
            key: None,
            line: None,
            tile: None,
            message: message.into(),
        }
    }

    pub fn in_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn for_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn at_tile(mut self, x: i32, y: i32, level: i16) -> Self {
        self.tile = Some((x, y, level));
        self
    }

    pub fn json(&self) -> Value {
        json!({
            "code": self.category.code(),
            "severity": "error",
            "category": self.category.name(),
            "file": self.file,
            "key": self.key,
            "line": self.line,
            "tile": self.tile.map(|(x, y, level)| [i64::from(x), i64::from(y), i64::from(level)]),
            "message": self.message,
            "action": self.category.action(),
        })
    }
}

impl From<ContentError> for Diagnostic {
    fn from(e: ContentError) -> Self {
        Diagnostic {
            category: e.kind.into(),
            file: Some(e.file),
            key: e.key,
            line: e.line,
            tile: None,
            message: e.message,
        }
    }
}

/// Say which file to open: the map square for something wrong at a tile, else the data file that defines the key.
pub fn locate(root: &Path, problems: &mut [Diagnostic]) {
    let mut defined = None;
    for d in problems.iter_mut().filter(|d| d.file.is_none()) {
        if let (Category::World | Category::Climb, Some((x, y, level))) = (d.category, d.tile) {
            let (sx, sy) = (x.div_euclid(64), y.div_euclid(64));
            let floor = if level == 0 {
                String::new()
            } else {
                format!(".L{level}")
            };
            d.file = Some(format!("maps/{sx}_{sy}{floor}.toml"));
            continue;
        }
        let Some(key) = &d.key else { continue };
        let defined = defined.get_or_insert_with(|| headers(root, "data"));
        if let Some((file, line)) = defined.get(key) {
            d.file = Some(file.clone());
            d.line = Some(*line);
        }
    }
}

/// Where each `kind.name` has its first table header: the file under `root` and the 1-based line.
fn headers(root: &Path, folder: &str) -> BTreeMap<String, (String, u32)> {
    let mut found = BTreeMap::new();
    let Ok(entries) = fs::read_dir(root.join(folder)) else {
        return found;
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let label = format!("{folder}/{name}");
        if path.is_dir() {
            for (key, at) in headers(root, &label) {
                found.entry(key).or_insert(at);
            }
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        for (line, number) in text.lines().zip(1..) {
            let Some(header) = line.trim().strip_prefix('[') else {
                continue;
            };
            let mut parts = header.trim_start_matches('[').split(['.', ']']);
            if let (Some(kind), Some(name)) = (parts.next(), parts.next()) {
                found
                    .entry(format!("{kind}.{name}"))
                    .or_insert((label.clone(), number));
            }
        }
    }
    found
}

/// The plain line people read: `file:line: key: message`, leaving out what is not there.
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}")?;
            if let Some(line) = self.line {
                write!(f, ":{line}")?;
            }
            f.write_str(": ")?;
        }
        if let Some(key) = &self.key {
            write!(f, "{key}: ")?;
        }
        f.write_str(&self.message)
    }
}

pub fn from_errors(errors: Vec<ContentError>) -> Vec<Diagnostic> {
    errors.into_iter().map(Diagnostic::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_leaves_out_what_is_missing() {
        let d = Diagnostic::new(Category::Models, "x does not exist").for_key("npc.b");
        assert_eq!(d.to_string(), "npc.b: x does not exist");
        let d = Diagnostic::new(Category::Lock, "bad").in_file("ids.lock");
        assert_eq!(d.to_string(), "ids.lock: bad");
        assert_eq!(
            Diagnostic::new(Category::Script, "oops").to_string(),
            "oops"
        );
    }

    #[test]
    fn a_problem_says_which_file_to_open() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("data/npcs")).unwrap();
        fs::write(
            root.path().join("data/npcs/a.toml"),
            "# x\n[npc.b]\nname = \"B\"\n",
        )
        .unwrap();
        let mut problems = [
            Diagnostic::new(Category::Models, "no model").for_key("npc.b"),
            Diagnostic::new(Category::World, "cannot be reached")
                .for_key("npc.b")
                .at_tile(70, -3, -1),
        ];
        locate(root.path(), &mut problems);
        assert_eq!(problems[0].file.as_deref(), Some("data/npcs/a.toml"));
        assert_eq!(problems[0].line, Some(2));
        assert_eq!(problems[1].file.as_deref(), Some("maps/1_-1.L-1.toml"));
    }

    #[test]
    fn codes_are_unique_and_never_renumbered() {
        let all = [
            (Category::Syntax, "LN-CONTENT-001"),
            (Category::Key, "LN-CONTENT-003"),
            (Category::Definition, "LN-CONTENT-004"),
            (Category::Reference, "LN-CONTENT-005"),
            (Category::Map, "LN-CONTENT-006"),
            (Category::Lock, "LN-CONTENT-007"),
            (Category::Script, "LN-CONTENT-008"),
            (Category::Typings, "LN-CONTENT-009"),
            (Category::Assets, "LN-CONTENT-010"),
            (Category::Models, "LN-CONTENT-011"),
            (Category::Schema, "LN-CONTENT-012"),
            (Category::Cycle, "LN-CONTENT-013"),
            (Category::World, "LN-CONTENT-014"),
            (Category::Climb, "LN-WORLD-001"),
        ];
        for (category, code) in all {
            assert_eq!(category.code(), code);
        }
    }
}
