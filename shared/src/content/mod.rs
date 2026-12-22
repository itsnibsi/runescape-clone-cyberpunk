//! Content definitions: TOML under `<content>/data/`, referred to everywhere by stable `kind.name` keys.
//!
//! The server, `content-check` and (later) the client all load through here, so they cannot disagree.

mod defs;
mod ids;
mod load;
#[cfg(feature = "schema")]
pub mod schema;
mod suggest;
mod typings;
mod work;

pub use defs::{
    AbilityDef, BleedDef, ContainerDef, Data, DataValue, Defs, DropDef, DropsDef, Facing, FightDef,
    GearDef, GuardDef, ImplantDef, ItemDef, Kind, NpcDef, ObjectDef, ObjectShape, QuestDef,
    QuestStepDef, RecipeDef, ShopDef, Stacking, StatDef, StockDef, VarDef, VarValue, VarbitDef,
    WearDef,
};
pub use ids::IdLock;
pub use load::{ContentError, ErrorKind, header_line, load_defs, load_texts, valid_name};
use std::path::Path;
pub use suggest::{did_you_mean, nearest};
pub use typings::{FORMULAS, Formula, TYPINGS_FILE, definitions};
pub use work::{BurnDef, GatherDef, MakeDef, gather_of, make_of};

/// File name of the id lock inside the content directory.
pub const LOCK_FILE: &str = "ids.lock";

/// Definitions together with their ids, known to agree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    pub defs: Defs,
    pub ids: IdLock,
}

fn lock_errors(messages: Vec<String>) -> Vec<ContentError> {
    messages
        .into_iter()
        .map(|message| ContentError::new(ErrorKind::Lock, LOCK_FILE, None, message))
        .collect()
}

impl Content {
    /// Load `root/data` and `root/ids.lock`. This only reads: `content-check` is what writes the lock.
    pub fn load(root: &Path) -> Result<Content, Vec<ContentError>> {
        let defs = load_defs(root)?;
        let text = std::fs::read_to_string(root.join(LOCK_FILE))
            .map_err(|e| lock_errors(vec![format!("cannot read: {e}")]))?;
        let ids = IdLock::parse(&text).map_err(lock_errors)?;
        let content = Content { defs, ids };
        content.check()?;
        Ok(content)
    }

    /// Whether the engine can use these definitions, and every one has its id.
    pub fn check(&self) -> Result<(), Vec<ContentError>> {
        let Content { defs, ids } = self;
        if !defs.containers.is_empty()
            && let Err(message) = crate::containers::Layout::new(defs)
        {
            return Err(vec![ContentError::new(
                ErrorKind::Reference,
                "data",
                None,
                message,
            )]);
        }
        // Content that declares no stats has no skills to speak of; what it does declare must be what the engine reads.
        if !defs.stats.is_empty()
            && let Err(message) = crate::stats::StatTable::new(defs)
        {
            return Err(vec![ContentError::new(
                ErrorKind::Reference,
                "data",
                None,
                message,
            )]);
        }
        let problems = ids.problems(defs);
        if problems.is_empty() {
            Ok(())
        } else {
            Err(lock_errors(problems))
        }
    }
}
