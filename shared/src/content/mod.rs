//! Content definitions: TOML under `<content>/data/`, referred to everywhere by stable `kind.name` keys.
//!
//! The server, `content-check` and (later) the client all load through here, so they cannot disagree.

mod defs;
mod ids;
mod load;

pub use defs::{
    AbilityDef, BleedDef, BurnDef, Defs, DropDef, DropsDef, Facing, FightDef, GatherDef, GearDef,
    GuardDef, ImplantDef, ItemDef, Kind, NpcDef, ObjectDef, ObjectShape, QuestDef, QuestStepDef,
    RecipeDef, ShopDef, StockDef, VarDef, VarValue, VarbitDef, WearDef,
};
pub use ids::IdLock;
pub use load::{ContentError, load_defs};
use std::path::Path;

/// File name of the id lock inside the content directory.
pub const LOCK_FILE: &str = "ids.lock";

/// Definitions together with their ids, known to agree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    pub defs: Defs,
    pub ids: IdLock,
}

impl Content {
    /// Load `root/data` and `root/ids.lock`. This only reads: `content-check` is what writes the lock.
    pub fn load(root: &Path) -> Result<Content, Vec<ContentError>> {
        let defs = load_defs(root)?;
        let errors = |messages: Vec<String>| {
            messages
                .into_iter()
                .map(|message| ContentError {
                    file: LOCK_FILE.to_string(),
                    key: None,
                    message,
                })
                .collect::<Vec<_>>()
        };
        let text = std::fs::read_to_string(root.join(LOCK_FILE))
            .map_err(|e| errors(vec![format!("cannot read: {e}")]))?;
        let ids = IdLock::parse(&text).map_err(errors)?;
        let problems = ids.problems(&defs);
        if !problems.is_empty() {
            return Err(errors(problems));
        }
        Ok(Content { defs, ids })
    }
}
