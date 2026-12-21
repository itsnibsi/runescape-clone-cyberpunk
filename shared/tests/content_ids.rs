#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]
use shared::content::{Content, Defs, IdLock, ItemDef, NpcDef};
use std::fs;
use tempfile::TempDir;

fn defs(items: &[&str], npcs: &[&str]) -> Defs {
    let mut defs = Defs::default();
    for name in items {
        let def = ItemDef {
            name: "N".into(),
            examine: "E".into(),
            value: 0,
            weight_g: 0,
            stackable: false,
            tradeable: false,
            actions: Vec::new(),
            wear: None,
            model: String::new(),
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
            data: Default::default(),
        };
        defs.items.insert(format!("item.{name}"), def);
    }
    for name in npcs {
        let def = NpcDef {
            name: "N".into(),
            examine: "E".into(),
            model: "n.tscn".into(),
            combat_level: None,
            size: 1,
            options: Vec::new(),
            says: Vec::new(),
            facing: Default::default(),
            shop: None,
            gather: None,
            in_water: false,
            fight: None,
            clinic: false,
            role: String::new(),
            data: Default::default(),
        };
        defs.npcs.insert(format!("npc.{name}"), def);
    }
    defs
}

fn locked(items: &[&str]) -> IdLock {
    let mut lock = IdLock::default();
    lock.assign(&defs(items, &[])).unwrap();
    lock
}

fn parse_error(text: &str) -> String {
    IdLock::parse(text).expect_err(text).join("\n")
}

#[test]
fn new_keys_get_the_next_id_per_kind_and_existing_ids_stay() {
    let mut lock = IdLock::default();
    let added = lock.assign(&defs(&["b", "c"], &["m"])).unwrap();
    let expected = [("item.b", 1), ("item.c", 2), ("npc.m", 1)].map(|(k, i)| (k.to_string(), i));
    assert_eq!(added, expected);
    // "a" sorts before the others but must not take their numbers.
    let added = lock.assign(&defs(&["a", "b", "c"], &["m"])).unwrap();
    assert_eq!(added, [("item.a".to_string(), 3)]);
    assert_eq!(lock.id("item.b"), Some(1));
    assert_eq!(lock.id("item.c"), Some(2));
    assert!(lock.problems(&defs(&["a", "b", "c"], &["m"])).is_empty());
}

#[test]
fn a_key_without_an_id_is_a_problem() {
    let problems = locked(&["a"]).problems(&defs(&["a", "b"], &[]));
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("item.b"), "{problems:?}");
}

#[test]
fn a_hand_rename_is_reported_and_gets_no_new_id() {
    let mut lock = locked(&["old"]);
    let after = defs(&["new"], &[]);
    let problems = lock.problems(&after).join("\n");
    assert!(problems.contains("item.old"), "{problems}");
    let before = lock.clone();
    let refused = lock.assign(&after).unwrap_err().join("\n");
    assert!(refused.contains("item.old"), "{refused}");
    assert!(refused.contains("--rename"), "{refused}");
    assert_eq!(lock, before);
}

#[test]
fn rename_keeps_the_id() {
    let mut lock = locked(&["old", "other"]);
    let after = defs(&["new", "other"], &[]);
    lock.rename(&after, "item.old", "item.new").unwrap();
    assert_eq!(lock.id("item.new"), Some(1));
    assert_eq!(lock.id("item.old"), None);
    assert!(lock.problems(&after).is_empty());
}

#[test]
fn rename_refuses_anything_doubtful() {
    let mut lock = locked(&["a", "b"]);
    let before = lock.clone();
    // The old key is still defined.
    assert!(
        lock.rename(&defs(&["a", "b", "c"], &[]), "item.a", "item.c")
            .is_err()
    );
    // The new key is not defined (a typo).
    assert!(
        lock.rename(&defs(&["b", "c"], &[]), "item.a", "item.cc")
            .is_err()
    );
    // The new key already has an id.
    assert!(lock.rename(&defs(&["b"], &[]), "item.a", "item.b").is_err());
    // The old key was never locked.
    assert!(lock.rename(&defs(&["c"], &[]), "item.z", "item.c").is_err());
    // Different kinds.
    assert!(
        lock.rename(&defs(&["b"], &["c"]), "item.a", "npc.c")
            .is_err()
    );
    assert_eq!(lock, before);
}

#[test]
fn retired_ids_are_never_handed_out_again() {
    let mut lock = locked(&["a", "b"]);
    assert!(
        lock.retire(&defs(&["a", "b"], &[]), "item.b").is_err(),
        "still defined"
    );
    assert!(
        lock.retire(&defs(&["a"], &[]), "item.zz").is_err(),
        "never locked"
    );
    lock.retire(&defs(&["a"], &[]), "item.b").unwrap();
    assert_eq!(lock.id("item.b"), None);
    assert!(lock.problems(&defs(&["a"], &[])).is_empty());
    let added = lock.assign(&defs(&["a", "c"], &[])).unwrap();
    assert_eq!(added, [("item.c".to_string(), 3)]);
    // Bringing a retired key back is refused rather than quietly renumbered.
    let back = defs(&["a", "b", "c"], &[]);
    assert!(lock.problems(&back).join("\n").contains("retired"));
    assert!(lock.assign(&back).is_err());
}

#[test]
fn text_round_trips_byte_for_byte() {
    let mut lock = locked(&["b", "a", "gone"]);
    lock.retire(&defs(&["a", "b"], &[]), "item.gone").unwrap();
    let text = lock.to_text();
    let again = IdLock::parse(&text).unwrap();
    assert_eq!(again, lock);
    assert_eq!(again.to_text(), text);
    assert!(!text.contains('\r'));
    assert_eq!(
        IdLock::parse(&IdLock::default().to_text()).unwrap(),
        IdLock::default()
    );
}

#[test]
fn a_merge_that_gives_two_keys_one_id_is_an_error() {
    let text = "version = 1\n[next]\nitem = 3\n[item]\na = 1\nb = 2\nc = 2\n";
    let error = parse_error(text);
    assert!(
        error.contains("item.b") && error.contains("item.c"),
        "{error}"
    );
    let retired = "version = 1\n[next]\nitem = 2\n[item]\na = 1\n[retired.item]\nb = 1\n";
    assert!(parse_error(retired).contains("item.b"));
}

#[test]
fn damaged_files_are_refused() {
    parse_error("");
    parse_error("version = 1\n[next]\nitem = ");
    parse_error("not toml [");
    assert!(parse_error("version = 2\n").contains("version"));
    // A line lost from the middle or the end.
    assert!(parse_error("version = 1\n[next]\nitem = 4\n[item]\na = 1\nc = 3\n").contains("item"));
    assert!(parse_error("version = 1\n[next]\nitem = 3\n[item]\na = 1\n").contains("item"));
    // Entries with no counter, a zero id, an id past the counter, an unknown table.
    parse_error("version = 1\n[item]\na = 1\n");
    parse_error("version = 1\n[next]\nitem = 2\n[item]\na = 0\n");
    parse_error("version = 1\n[next]\nitem = 2\n[item]\na = 5\n");
    parse_error("version = 1\n[itme]\na = 1\n");
    // One key both live and retired.
    parse_error("version = 1\n[next]\nitem = 3\n[item]\na = 1\n[retired.item]\na = 2\n");
}

#[test]
fn content_load_needs_definitions_and_a_matching_lock() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("data")).unwrap();
    let item = "[item.a]\nname = \"N\"\nexamine = \"E\"\n";
    fs::write(dir.path().join("data/a.toml"), item).unwrap();

    let missing = Content::load(dir.path()).unwrap_err();
    assert_eq!(missing[0].file, "ids.lock");

    fs::write(dir.path().join("ids.lock"), IdLock::default().to_text()).unwrap();
    let unlocked = Content::load(dir.path()).unwrap_err();
    assert!(unlocked[0].to_string().contains("item.a"), "{unlocked:?}");

    fs::write(dir.path().join("ids.lock"), locked(&["a"]).to_text()).unwrap();
    let content = Content::load(dir.path()).unwrap();
    assert_eq!(content.ids.id("item.a"), Some(1));
    assert_eq!(content.defs.items.len(), 1);
}
