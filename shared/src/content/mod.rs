//! Content definitions: TOML under `<content>/data/`, referred to everywhere by stable `kind.name` keys.
//!
//! The server, `content-check` and (later) the client all load through here, so they cannot disagree.

mod defs;
mod load;

pub use defs::{Defs, ItemDef, Kind, NpcDef, ObjectDef, VarDef, VarValue, VarbitDef};
pub use load::{ContentError, load_defs};
