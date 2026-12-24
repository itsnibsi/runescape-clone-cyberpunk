//! The saved form of a character: versioned JSON with a forward migration chain (empty since the schema restarted at 1).
//!
//! Rules (docs/design/persistence.md): a save from an older version migrates forward when a step exists; a save from a *newer* version is
//! refused (`FromFuture`) rather than guessed at; a save that cannot be parsed is `Corrupt`. Callers must never replace
//! a row they could not read.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::{LostStack, RecoveryCache};

/// Schema written by this build.
pub const CURRENT_SCHEMA: u32 = 1;

/// Everything about a character that survives logout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterSnapshot {
    pub position: TileCoord,
    /// 0 to `RUN_ENERGY_MAX`.
    pub run_energy: u16,
    /// The client's interface layout, opaque to the server; empty for the default.
    pub layout: String,
    /// Filled inventory slots.
    pub inventory: Vec<SlotItem>,
    /// What is worn, by gear slot.
    pub worn: Vec<SlotItem>,
    /// What is in the bank, with no gaps.
    pub bank: Vec<SlotItem>,
    /// Script variables that differ from their default, as `(content id, value)`.
    pub vars: Vec<(u32, i32)>,
    /// XP by stat number, for every stat.
    pub skills: Vec<(u8, u32)>,
    /// The current value of each pool stat (`pool = true`: hit points) that is below its level, as `(stat number,
    /// value)`; one not listed is full.
    pub pools: Vec<(u8, u32)>,
    /// What waits where the character was knocked out.
    pub cache: Option<RecoveryCache>,
    /// Fitted implants, by implant slot.
    pub implants: Vec<SlotItem>,
    /// Implant charge, 0 to 100.
    pub charge: u8,
    /// Line stops walked to, by the content id of their board; `None` is a save from before stops were found, which
    /// knows them all.
    pub known_stops: Option<Vec<u32>>,
    /// What was never fetched from where the character fell, for sale back to them.
    pub lost: Vec<LostStack>,
    /// Canonical names not to be heard. Newer than the oldest saves of this schema, which ignore nobody.
    #[serde(default)]
    pub ignored: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SnapshotError {
    #[error("saved character is corrupt: {0}")]
    Corrupt(String),
    #[error("saved character has schema {found}, newer than this server's {current}")]
    FromFuture { found: u32, current: u32 },
}

/// One migration step: rewrites a snapshot of schema `n` into schema `n + 1`. `MIGRATIONS[0]` upgrades 1 to 2.
pub type Migration = fn(&mut Value) -> Result<(), String>;

/// The steps from schema 1 up to [`CURRENT_SCHEMA`]. Empty: the schema restarted at 1 with the rework (2026-12-21,
/// one player, no saves worth keeping). Append a step when the shape next changes and a save should survive it.
pub const MIGRATIONS: &[Migration] = &[];

impl CharacterSnapshot {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("snapshot serializes")
    }

    /// Parse a stored row, migrating it to the current schema.
    pub fn from_stored(schema_version: u32, json: &str) -> Result<Self, SnapshotError> {
        Self::from_stored_with(schema_version, json, CURRENT_SCHEMA, MIGRATIONS)
    }

    /// [`Self::from_stored`] with an explicit chain, so the migration machinery is testable before a real step exists.
    pub fn from_stored_with(
        schema_version: u32,
        json: &str,
        current: u32,
        steps: &[Migration],
    ) -> Result<Self, SnapshotError> {
        if schema_version == 0 {
            return Err(SnapshotError::Corrupt("schema version 0".into()));
        }
        if schema_version > current {
            return Err(SnapshotError::FromFuture {
                found: schema_version,
                current,
            });
        }
        let mut value: Value =
            serde_json::from_str(json).map_err(|e| SnapshotError::Corrupt(e.to_string()))?;
        for from in schema_version..current {
            let step = steps.get(from as usize - 1).ok_or_else(|| {
                SnapshotError::Corrupt(format!("no migration from schema {from}"))
            })?;
            step(&mut value)
                .map_err(|e| SnapshotError::Corrupt(format!("migration {from}: {e}")))?;
        }
        serde_json::from_value(value).map_err(|e| SnapshotError::Corrupt(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::constants::RUN_ENERGY_MAX;
    use shared::implant::CHARGE_MAX;

    fn snap(x: i32) -> CharacterSnapshot {
        CharacterSnapshot {
            position: TileCoord::new(x, 7, 0),
            run_energy: RUN_ENERGY_MAX,
            layout: String::new(),
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            vars: Vec::new(),
            skills: Vec::new(),
            pools: Vec::new(),
            cache: None,
            implants: Vec::new(),
            charge: CHARGE_MAX,
            known_stops: None,
            lost: Vec::new(),
            ignored: Vec::new(),
        }
    }

    #[test]
    fn round_trips() {
        let s = snap(-5);
        assert_eq!(
            CharacterSnapshot::from_stored(CURRENT_SCHEMA, &s.to_json()).unwrap(),
            s
        );
    }

    #[test]
    fn a_save_from_before_ignoring_ignores_nobody() {
        let mut old = serde_json::to_value(snap(3)).unwrap();
        old.as_object_mut().unwrap().remove("ignored").unwrap();
        let read = CharacterSnapshot::from_stored(1, &old.to_string()).unwrap();
        assert_eq!(read, snap(3));
    }

    #[test]
    fn a_character_below_ground_round_trips() {
        let mut s = snap(40);
        s.position = TileCoord::new(40, 33, -2);
        assert_eq!(
            CharacterSnapshot::from_stored(CURRENT_SCHEMA, &s.to_json()).unwrap(),
            s
        );
    }

    #[test]
    fn unknown_extra_fields_are_tolerated() {
        let mut json: Value = serde_json::from_str(&snap(1).to_json()).unwrap();
        json["mood"] = "tired".into();
        let loaded = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &json.to_string()).unwrap();
        assert_eq!(loaded, snap(1));
    }

    #[test]
    fn newer_schema_is_refused() {
        assert_eq!(
            CharacterSnapshot::from_stored(99, "{}"),
            Err(SnapshotError::FromFuture {
                found: 99,
                current: CURRENT_SCHEMA
            })
        );
    }

    #[test]
    fn garbage_and_wrong_shapes_are_corrupt() {
        for (v, json) in [
            (1, "not json"),
            (1, ""),
            (1, "{}"),
            (1, r#"{"position":"here"}"#),
            (0, r#"{"position":{"x":1,"y":2,"plane":0}}"#),
        ] {
            assert!(
                matches!(
                    CharacterSnapshot::from_stored(v, json),
                    Err(SnapshotError::Corrupt(_))
                ),
                "{json:?}"
            );
        }
    }

    // A fake two-step chain: v1 stored `pos: [x, y]`; v2 renamed it to `position` as an object; v3 added plane.
    fn v1_to_v2(v: &mut Value) -> Result<(), String> {
        let arr = v["pos"].take();
        let a = arr.as_array().ok_or("pos is not an array")?;
        v["position"] = serde_json::json!({ "x": a[0], "y": a[1] });
        v.as_object_mut().unwrap().remove("pos");
        Ok(())
    }
    fn v2_to_v3(v: &mut Value) -> Result<(), String> {
        v["position"]["plane"] = 0.into();
        v["run_energy"] = 0.into();
        v["layout"] = "".into();
        v["inventory"] = Value::Array(Vec::new());
        v["worn"] = Value::Array(Vec::new());
        v["bank"] = Value::Array(Vec::new());
        v["vars"] = Value::Array(Vec::new());
        v["skills"] = Value::Array(Vec::new());
        v["pools"] = Value::Array(Vec::new());
        v["cache"] = Value::Null;
        v["implants"] = Value::Array(Vec::new());
        v["charge"] = 100.into();
        v["lost"] = Value::Array(Vec::new());
        Ok(())
    }

    #[test]
    fn migration_chain_runs_every_step_from_the_stored_version() {
        let steps: &[Migration] = &[v1_to_v2, v2_to_v3];
        let from_v1 = CharacterSnapshot::from_stored_with(1, r#"{"pos":[4,5]}"#, 3, steps);
        assert_eq!(from_v1.unwrap().position, TileCoord::new(4, 5, 0));
        let from_v2 =
            CharacterSnapshot::from_stored_with(2, r#"{"position":{"x":6,"y":7}}"#, 3, steps);
        assert_eq!(from_v2.unwrap().position, TileCoord::new(6, 7, 0));
    }

    #[test]
    fn failing_or_missing_migration_is_corrupt_not_a_panic() {
        let steps: &[Migration] = &[v1_to_v2];
        assert!(matches!(
            CharacterSnapshot::from_stored_with(1, r#"{"pos":"x"}"#, 2, steps),
            Err(SnapshotError::Corrupt(_))
        ));
        assert!(matches!(
            CharacterSnapshot::from_stored_with(1, "{}", 3, steps),
            Err(SnapshotError::Corrupt(_))
        ));
    }
}
