//! The saved form of a character: versioned JSON with a forward migration chain.
//!
//! Rules (docs/design/persistence.md): a save from an older version migrates forward, never fails; a save from a *newer* version is
//! refused (`FromFuture`) rather than guessed at; a save that cannot be parsed is `Corrupt`. Callers must never replace
//! a row they could not read.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use shared::constants::RUN_ENERGY_MAX;
use shared::coords::TileCoord;
use shared::implant::CHARGE_MAX;
use shared::inventory::SlotItem;
use shared::protocol::{LostStack, RecoveryCache};

/// Schema written by this build.
pub const CURRENT_SCHEMA: u32 = 16;

/// Everything about a character that survives logout. Grows with inventory, skills and vars in later steps; each
/// addition is a new schema version with a migration step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterSnapshot {
    pub position: TileCoord,
    /// 0 to `RUN_ENERGY_MAX` (schema 2).
    pub run_energy: u16,
    /// The client's interface layout, opaque to the server; empty for the default (schema 3).
    pub layout: String,
    /// Filled inventory slots (schema 4).
    pub inventory: Vec<SlotItem>,
    /// What is worn, by gear slot (schema 5).
    pub worn: Vec<SlotItem>,
    /// What is in the bank, with no gaps (schema 6).
    pub bank: Vec<SlotItem>,
    /// Script variables that differ from their default, as `(content id, value)` (schema 7).
    pub vars: Vec<(u32, i32)>,
    /// XP by `Skill::index`, for the skills with any (schema 8).
    pub skills: Vec<(u8, u32)>,
    /// Health points; `None` is full health (schema 9).
    pub health: Option<u32>,
    /// What waits where the character was knocked out (schema 10).
    pub cache: Option<RecoveryCache>,
    /// Fitted implants, by implant slot (schema 11).
    pub implants: Vec<SlotItem>,
    /// Implant charge, 0 to 100 (schema 11).
    pub charge: u8,
    /// Line stops walked to, by the content id of their board; `None` is a save from before stops were found, which
    /// knows them all (schema 15).
    pub known_stops: Option<Vec<u32>>,
    /// What was never fetched from where the character fell, for sale back to them (schema 16).
    pub lost: Vec<LostStack>,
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

/// The steps from schema 1 up to [`CURRENT_SCHEMA`]. Append one when the schema changes.
pub const MIGRATIONS: &[Migration] = &[
    add_run_energy,
    add_layout,
    add_inventory,
    add_worn,
    add_bank,
    add_vars,
    add_skills,
    add_health,
    add_cache,
    add_implants,
    add_cargo,
    add_riding,
    retire_handcar,
    add_known_stops,
    add_lost,
];

fn add_run_energy(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("run_energy".into(), RUN_ENERGY_MAX.into());
    Ok(())
}

fn add_layout(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("layout".into(), "".into());
    Ok(())
}

fn add_inventory(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("inventory".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_worn(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("worn".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_bank(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("bank".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_vars(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("vars".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_skills(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("skills".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_health(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("health".into(), Value::Null);
    Ok(())
}

fn add_cache(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("cache".into(), Value::Null);
    Ok(())
}

fn add_cargo(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("cargo".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_riding(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("riding".into(), false.into());
    Ok(())
}

/// The handcar and its cargo bed are gone (schema 14): whatever was on the bed moves to the bank, or to the
/// inventory if the bank is full, and a save with nowhere to put it all is refused rather than losing anything.
fn retire_handcar(value: &mut Value) -> Result<(), String> {
    use shared::inventory::{BANK_SLOTS, INVENTORY_SLOTS};
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.remove("riding");
    let Some(Value::Array(cargo)) = fields.remove("cargo") else {
        return Ok(());
    };
    let mut waiting = cargo;
    for (store, size) in [("bank", BANK_SLOTS), ("inventory", INVENTORY_SLOTS)] {
        let Some(Value::Array(held)) = fields.get_mut(store) else {
            continue;
        };
        let mut taken: Vec<u64> = held.iter().filter_map(|s| s["slot"].as_u64()).collect();
        let mut left = Vec::new();
        for mut stack in waiting {
            // A hand-edited or damaged save must be refused, not panic on `stack["slot"] = ..`.
            if !stack.is_object() {
                return Err("a cargo entry is not an object".into());
            }
            match (0..size as u64).find(|s| !taken.contains(s)) {
                Some(slot) => {
                    taken.push(slot);
                    stack["slot"] = slot.into();
                    held.push(stack);
                }
                None => left.push(stack),
            }
        }
        waiting = left;
    }
    if waiting.is_empty() {
        Ok(())
    } else {
        Err("no room in the bank or the inventory for the cargo bed".into())
    }
}

/// Stops must be walked to (schema 15). A save from before has already had the whole line, so it keeps it: `null`.
fn add_known_stops(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("known_stops".into(), Value::Null);
    Ok(())
}

fn add_lost(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("lost".into(), Value::Array(Vec::new()));
    Ok(())
}

fn add_implants(value: &mut Value) -> Result<(), String> {
    let fields = value.as_object_mut().ok_or("not an object")?;
    fields.insert("implants".into(), Value::Array(Vec::new()));
    fields.insert("charge".into(), CHARGE_MAX.into());
    Ok(())
}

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
    #[test]
    fn a_damaged_cargo_entry_is_refused_not_a_panic() {
        for cargo in [
            serde_json::json!([5]),
            serde_json::json!(["x"]),
            serde_json::json!([null]),
        ] {
            let mut v = serde_json::json!({ "bank": [], "inventory": [], "cargo": cargo });
            assert!(retire_handcar(&mut v).is_err(), "{v}");
        }
    }

    use super::*;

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
            health: None,
            cache: None,
            implants: Vec::new(),
            charge: CHARGE_MAX,
            known_stops: None,
            lost: Vec::new(),
        }
    }

    #[test]
    fn a_save_from_before_buying_back_has_nothing_held() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100,"known_stops":null}"#;
        let loaded = CharacterSnapshot::from_stored(15, old).unwrap();
        assert!(loaded.lost.is_empty());
        let saved = CharacterSnapshot {
            lost: vec![LostStack {
                item: 7,
                count: 3,
                ticks_left: 9,
            }],
            ..snap(1)
        };
        let again = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &saved.to_json()).unwrap();
        assert_eq!(again, saved);
    }

    #[test]
    fn a_cargo_bed_from_before_the_drones_goes_to_the_bank_and_loses_nothing() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[{"slot":0,"item":7,"count":2}],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100,"cargo":[{"slot":0,"item":9,"count":5},{"slot":3,"item":11,"count":1}],"riding":true}"#;
        let loaded = CharacterSnapshot::from_stored(13, old).unwrap();
        let banked: Vec<(u32, u32)> = loaded.bank.iter().map(|s| (s.item, s.count)).collect();
        assert_eq!(banked, [(7, 2), (9, 5), (11, 1)]);
        let slots: Vec<u8> = loaded.bank.iter().map(|s| s.slot).collect();
        assert_eq!(slots, [0, 1, 2], "each in a free slot");
    }

    #[test]
    fn a_save_from_before_the_cargo_bed_loads_unchanged() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100}"#;
        let loaded = CharacterSnapshot::from_stored(11, old).unwrap();
        assert!(loaded.bank.is_empty());
    }

    #[test]
    fn a_save_from_before_the_recovery_cache_loads_without_one() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[],"skills":[],"health":12}"#;
        let loaded = CharacterSnapshot::from_stored(9, old).unwrap();
        assert_eq!((loaded.health, loaded.cache), (Some(12), None));
        let saved = CharacterSnapshot {
            cache: Some(RecoveryCache {
                position: TileCoord::new(1, 2, -1),
                items: vec![shared::inventory::ItemStack { item: 3, count: 4 }],
                ticks_left: 77,
            }),
            ..snap(1)
        };
        let again = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &saved.to_json()).unwrap();
        assert_eq!(again, saved);
    }

    #[test]
    fn a_save_from_before_implants_loads_with_none_and_full_charge() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[{"slot":0,"item":9,"count":1}],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null}"#;
        let loaded = CharacterSnapshot::from_stored(10, old).unwrap();
        assert_eq!((loaded.implants.len(), loaded.charge), (0, 100));
        assert_eq!(loaded.inventory.len(), 1);
        let saved = CharacterSnapshot {
            implants: vec![SlotItem {
                slot: 3,
                item: 9,
                count: 1,
            }],
            charge: 15,
            known_stops: None,
            ..snap(1)
        };
        let again = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &saved.to_json()).unwrap();
        assert_eq!(again, saved);
    }

    #[test]
    fn a_save_from_before_health_loads_at_full_health() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[],"skills":[[3,83]]}"#;
        let loaded = CharacterSnapshot::from_stored(8, old).unwrap();
        assert_eq!((loaded.health, loaded.skills), (None, vec![(3, 83)]));
        let saved = CharacterSnapshot {
            health: Some(42),
            ..snap(1)
        };
        let again = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &saved.to_json()).unwrap();
        assert_eq!(again.health, Some(42));
    }

    #[test]
    fn a_save_from_before_skills_loads_with_no_xp() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[[2,1]]}"#;
        let loaded = CharacterSnapshot::from_stored(7, old).unwrap();
        assert_eq!((loaded.vars, loaded.skills), (vec![(2, 1)], Vec::new()));
        assert_eq!(CURRENT_SCHEMA, 16);
    }

    #[test]
    fn a_save_from_before_stops_were_found_knows_them_all_and_found_ones_round_trip() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[],"vars":[],"skills":[],"health":null,"cache":null,"implants":[],"charge":100}"#;
        let loaded = CharacterSnapshot::from_stored(14, old).unwrap();
        assert_eq!(loaded.known_stops, None);
        let saved = CharacterSnapshot {
            known_stops: Some(vec![4, 9]),
            ..snap(1)
        };
        let again = CharacterSnapshot::from_stored(CURRENT_SCHEMA, &saved.to_json()).unwrap();
        assert_eq!(again.known_stops, Some(vec![4, 9]));
    }

    #[test]
    fn a_save_from_before_vars_loads_with_none() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":50,"layout":"","inventory":[],"worn":[],"bank":[]}"#;
        let loaded = CharacterSnapshot::from_stored(6, old).unwrap();
        assert_eq!((loaded.run_energy, loaded.vars), (50, Vec::new()));
    }

    #[test]
    fn a_save_from_before_run_energy_loads_with_a_full_bar() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0}}"#;
        let loaded = CharacterSnapshot::from_stored(1, old).unwrap();
        assert_eq!(loaded.position, TileCoord::new(3, 4, 0));
        assert_eq!(loaded.run_energy, 10_000);
    }

    #[test]
    fn a_save_from_before_layouts_loads_without_one() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":12}"#;
        let loaded = CharacterSnapshot::from_stored(2, old).unwrap();
        assert_eq!(loaded.run_energy, 12);
        assert_eq!(loaded.layout, "");
    }

    #[test]
    fn a_save_from_before_inventories_loads_empty_handed() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":12,"layout":""}"#;
        let loaded = CharacterSnapshot::from_stored(3, old).unwrap();
        assert!(loaded.inventory.is_empty());
    }

    #[test]
    fn a_save_from_before_equipment_loads_wearing_nothing() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":12,"layout":"","inventory":[{"slot":1,"item":7,"count":1}]}"#;
        let loaded = CharacterSnapshot::from_stored(4, old).unwrap();
        assert_eq!(loaded.inventory.len(), 1);
        assert!(loaded.worn.is_empty());
    }

    #[test]
    fn a_save_from_before_the_bank_loads_with_an_empty_one() {
        let old = r#"{"position":{"x":3,"y":4,"plane":0},"run_energy":12,"layout":"","inventory":[],"worn":[{"slot":0,"item":7,"count":1}]}"#;
        let loaded = CharacterSnapshot::from_stored(5, old).unwrap();
        assert_eq!(loaded.worn.len(), 1);
        assert!(loaded.bank.is_empty());
    }

    #[test]
    fn round_trips() {
        let s = snap(-5);
        assert_eq!(
            CharacterSnapshot::from_stored(CURRENT_SCHEMA, &s.to_json()).unwrap(),
            s
        );
    }

    /// Levels became signed in protocol 22; stored numbers did not change, so no migration step.
    #[test]
    fn a_character_below_ground_round_trips() {
        let json = r#"{"position":{"x":40,"y":33,"plane":-2}}"#;
        let snapshot = CharacterSnapshot::from_stored(1, json).unwrap();
        assert_eq!(snapshot.position, TileCoord::new(40, 33, -2));
        let stored = snapshot.to_json();
        assert_eq!(
            CharacterSnapshot::from_stored(CURRENT_SCHEMA, &stored).unwrap(),
            snapshot
        );
    }

    #[test]
    fn hand_written_v1_fixture_loads() {
        let json = r#"{"position":{"x":40,"y":33,"plane":0}}"#;
        assert_eq!(
            CharacterSnapshot::from_stored(1, json).unwrap(),
            CharacterSnapshot {
                position: TileCoord::new(40, 33, 0),
                run_energy: RUN_ENERGY_MAX,
                layout: String::new(),
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                health: None,
                cache: None,
                implants: Vec::new(),
                charge: CHARGE_MAX,
                known_stops: None,
                lost: Vec::new(),
            }
        );
    }

    #[test]
    fn unknown_extra_fields_are_tolerated() {
        let json = r#"{"position":{"x":1,"y":2,"plane":0},"mood":"tired"}"#;
        assert_eq!(
            CharacterSnapshot::from_stored(1, json).unwrap().position,
            TileCoord::new(1, 2, 0)
        );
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
            (1, r#"{"position":{"x":1,"y":2,"plane":99999}}"#),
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
        v["health"] = Value::Null;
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
