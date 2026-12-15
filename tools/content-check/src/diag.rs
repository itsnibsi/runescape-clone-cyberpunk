//! One problem found by the checker, with a stable code. The code list is in `docs/design/content.md`.

use serde_json::{Value, json};
use shared::content::{ContentError, ErrorKind};
use std::fmt;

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
            Category::Syntax => "RB-CONTENT-001",
            Category::Definition => "RB-CONTENT-004",
            Category::Key => "RB-CONTENT-003",
            Category::Reference => "RB-CONTENT-005",
            Category::Map => "RB-CONTENT-006",
            Category::Lock => "RB-CONTENT-007",
            Category::Script => "RB-CONTENT-008",
            Category::Typings => "RB-CONTENT-009",
            Category::Assets => "RB-CONTENT-010",
            Category::Models => "RB-CONTENT-011",
            Category::Schema => "RB-CONTENT-012",
            Category::Cycle => "RB-CONTENT-013",
            Category::World => "RB-CONTENT-014",
            Category::Climb => "RB-WORLD-001",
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
            Category::Definition => "Fix the definition so it matches docs/design/content.md.",
            Category::Key => "Use a lowercase key (letters, digits, _) and define it only once.",
            Category::Reference => "Define the missing thing, or point at one that exists.",
            Category::Map => "Re-export the map from client/areas/ (it is generated).",
            Category::Lock => {
                "Run `cargo run -p content-check -- --write` (new keys), or --rename / --retire."
            }
            Category::Script => "Fix the script; scripts load as the server loads them.",
            Category::Typings => "Run `cargo run -p content-check -- --write`.",
            Category::Assets => {
                "List the file in THIRD_PARTY.md, or remove the entry (docs/design/assets.md)."
            }
            Category::World => "Open a way to it in client/areas/, or move it, then re-export.",
            Category::Climb => {
                "Clear the landing tile (in front of a ladder, past the top of stairs), or fix the pair, then re-export."
            }
            Category::Cycle => "Break the loop: an item cannot be made, even in part, from itself.",
            Category::Models => {
                "Add the model or icon under client/ (render the icons), or fix the path."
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

/// The plain line people read: `file: key: message`, leaving out what is not there.
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in [&self.file, &self.key].into_iter().flatten() {
            write!(f, "{part}: ")?;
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
    fn codes_are_unique_and_never_renumbered() {
        let all = [
            (Category::Syntax, "RB-CONTENT-001"),
            (Category::Key, "RB-CONTENT-003"),
            (Category::Definition, "RB-CONTENT-004"),
            (Category::Reference, "RB-CONTENT-005"),
            (Category::Map, "RB-CONTENT-006"),
            (Category::Lock, "RB-CONTENT-007"),
            (Category::Script, "RB-CONTENT-008"),
            (Category::Typings, "RB-CONTENT-009"),
            (Category::Assets, "RB-CONTENT-010"),
            (Category::Models, "RB-CONTENT-011"),
            (Category::Schema, "RB-CONTENT-012"),
            (Category::Cycle, "RB-CONTENT-013"),
            (Category::World, "RB-CONTENT-014"),
            (Category::Climb, "RB-WORLD-001"),
        ];
        for (category, code) in all {
            assert_eq!(category.code(), code);
        }
    }
}
