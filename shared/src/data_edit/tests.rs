use super::*;
use crate::content::{LOCK_FILE, TYPINGS_FILE};
use std::fs;
use tempfile::TempDir;

const ITEMS: &str = r#"# What the yard pays in.

# --- Scrap ---

# Bent, but it sells.
[item.scrap]
name = "Scrap" # as it is called
examine = "Bent."
model = "scrap.tscn"
stackable = true
tradeable = true
value = 2

[item.plank]
name = "Plank"
examine = "Wood."
tradeable = true
value = 2
model = "plank.tscn"

# --- Food ---

[item.pie]
name = "Pie"
examine = "Warm."
tradeable = true
value = 2
model = "pie.tscn"
heal = 5
actions = ["Eat"]
"#;

const SHOPS: &str = r#"[npc.bel]
name = "Bel"
examine = "Sells."
model = "bel.tscn"
options = ["Trade"]
shop = "shop.stall"

[shop.stall]
name = "Stall"
stock = [
    { item = "item.scrap", count = 10 }, # always
    # The good wood.
    { item = "item.plank", count = 5 },
]
"#;

const QUEST: &str = r#"[quest.errand]
name = "Errand"

[quest.errand.stages]
started = 1

[[quest.errand.steps]]
at = 0
text = "Ask."

[[quest.errand.steps]]
at = 1
text = "Go."
"#;

fn content() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let write = |file: &str, text: &str| {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("data/items/scrap.toml", ITEMS);
    write("data/shops.toml", SHOPS);
    write(
        "maps/0_0.toml",
        "[[npc]]\nkey = \"npc.bel\"\nx = 1\ny = 1\n",
    );
    write(
        "scripts/server/a.luau",
        "give(\"item.scrap\")\ngive('item.scrap')\n",
    );
    write(TYPINGS_FILE, "old\n");
    write(
        LOCK_FILE,
        "version = 1\n[next]\nitem = 4\nnpc = 2\nshop = 2\n[item]\npie = 3\nplank = 2\nscrap = 1\n\
         [npc]\nbel = 1\n[shop]\nstall = 1\n",
    );
    dir
}

fn open(dir: &TempDir) -> DataDocument {
    DataDocument::open(dir.path()).unwrap()
}

fn text(doc: &DataDocument, file: &str) -> String {
    doc.held.files[file].text.clone().unwrap_or_default()
}

fn field(name: &str) -> Vec<Step> {
    vec![Step::Field(name.into())]
}

/// `{ ... }`
fn table(text: &str) -> Value {
    text.parse().unwrap()
}

fn fields(text: &str) -> InlineTable {
    table(text).as_inline_table().unwrap().clone()
}

fn shipped() -> DataDocument {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    DataDocument::open(&root).unwrap()
}

/// Every place in a value that can be set on its own.
fn places(value: &Value, path: &mut Vec<Step>, out: &mut Vec<(Vec<Step>, Value)>) {
    let mut into = |step: Step, value: &Value| {
        path.push(step);
        out.push((path.clone(), value.clone()));
        places(value, path, out);
        path.pop();
    };
    match value {
        Value::InlineTable(fields) => fields
            .iter()
            .for_each(|(name, v)| into(Step::Field(name.into()), v)),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .for_each(|(i, v)| into(Step::At(i), v)),
        _ => {}
    }
}

/// The promise the editor stands on: every file we have reads and writes back byte for byte, and so it does when each
/// single field in it is set to what it already is. Nothing is laid out differently than it was.
#[test]
fn every_shipped_file_survives_being_edited() {
    let doc = shipped();
    let mut set = 0;
    for file in doc.files() {
        let before = text(&doc, &file);
        assert_eq!(doc.parsed[&file].to_string(), before, "{file}");
        for key in keys_of(&doc.parsed[&file]) {
            let mut found = Vec::new();
            places(&doc.value(&key).unwrap(), &mut Vec::new(), &mut found);
            let mut edited = doc.parsed[&file].clone();
            for (path, value) in found {
                // A table with a header of its own is not a value to be set whole.
                if value.is_inline_table() && !matches!(path.last(), Some(Step::At(_))) {
                    continue;
                }
                let headed = value
                    .as_array()
                    .is_some_and(|a| a.iter().any(Value::is_inline_table));
                if headed {
                    continue;
                }
                toml_ops::set(&mut edited, &key, &path, Some(&value)).unwrap();
                set += 1;
            }
            assert_eq!(edited.to_string(), before, "{file}: {key}");
        }
    }
    assert!(set > 5000, "only {set} fields were tried");
}

/// Taking an element out of a list and putting it back gives the file back.
#[test]
fn every_shipped_list_survives_losing_and_regaining_an_element() {
    let doc = shipped();
    let mut tried = 0;
    for file in doc.files() {
        for key in keys_of(&doc.parsed[&file]) {
            let mut found = Vec::new();
            places(&doc.value(&key).unwrap(), &mut Vec::new(), &mut found);
            for (path, value) in found {
                let Some(last) = value
                    .as_array()
                    .filter(|a| a.len() > 1)
                    .and_then(|a| a.get(a.len() - 1))
                else {
                    continue;
                };
                let at = value.as_array().unwrap().len() - 1;
                let mut one = path.clone();
                one.push(Step::At(at));
                let mut edited = doc.parsed[&file].clone();
                toml_ops::set(&mut edited, &key, &one, None).unwrap();
                toml_ops::insert(&mut edited, &key, &path, at, last, false).unwrap();
                toml_ops::shift(&mut edited, &key, &path, 0, at).unwrap();
                toml_ops::shift(&mut edited, &key, &path, at, 0).unwrap();
                let now = edited.to_string();
                assert_eq!(
                    toml::from_str::<toml::Table>(&now).unwrap(),
                    toml::from_str::<toml::Table>(&text(&doc, &file)).unwrap(),
                );
                assert_eq!(
                    now,
                    text(&doc, &file),
                    "{key} {}",
                    toml_ops::path_text(&path)
                );
                tried += 1;
            }
        }
    }
    assert!(tried > 100, "only {tried} lists were tried");
}

#[test]
fn a_field_changes_alone_and_keeps_its_comment() {
    let dir = content();
    let mut doc = open(&dir);
    let name = Value::from("Old scrap");
    doc.set("item.scrap", &field("name"), Some(&name), false)
        .unwrap();
    doc.set("item.scrap", &field("weight_g"), Some(&3.into()), false)
        .unwrap();
    doc.set("item.scrap", &field("stackable"), None, false)
        .unwrap();
    let expected = ITEMS
        .replace("name = \"Scrap\" #", "name = \"Old scrap\" #")
        .replace(
            "stackable = true\ntradeable = true\nvalue = 2\n",
            "tradeable = true\nvalue = 2\nweight_g = 3\n",
        );
    assert_eq!(text(&doc, "data/items/scrap.toml"), expected);
    assert_eq!(doc.dirty(), ["data/items/scrap.toml"]);
    assert_eq!(
        doc.changed_keys().into_iter().collect::<Vec<_>>(),
        ["item.scrap"]
    );
    while doc.undo().unwrap().is_some() {}
    assert_eq!(text(&doc, "data/items/scrap.toml"), ITEMS);
    assert!(doc.dirty().is_empty());
    while doc.redo().unwrap().is_some() {}
    assert_eq!(text(&doc, "data/items/scrap.toml"), expected);
}

#[test]
fn typing_is_one_step() {
    let dir = content();
    let mut doc = open(&dir);
    for name in ["P", "Pi", "Pig"] {
        doc.set("item.pie", &field("name"), Some(&name.into()), true)
            .unwrap();
    }
    doc.set("item.pie", &field("heal"), Some(&6.into()), true)
        .unwrap();
    assert_eq!(doc.undo_label(), Some("Set heal of item.pie"));
    doc.undo().unwrap();
    assert_eq!(doc.undo_label(), Some("Set name of item.pie"));
    doc.undo().unwrap();
    assert_eq!(doc.undo_label(), None);
    assert_eq!(text(&doc, "data/items/scrap.toml"), ITEMS);
}

#[test]
fn lists_keep_their_comments() {
    let dir = content();
    let mut doc = open(&dir);
    let stock = field("stock");
    let pie = table("{ item = \"item.pie\", count = 2 }");
    doc.insert("shop.stall", &stock, 2, &pie, false).unwrap();
    let count = [
        Step::Field("stock".into()),
        Step::At(0),
        Step::Field("count".into()),
    ];
    doc.set("shop.stall", &count, Some(&11.into()), false)
        .unwrap();
    let now = text(&doc, "data/shops.toml");
    assert!(
        now.contains("count = 11 }, # always\n    # The good wood.\n"),
        "{now}"
    );
    assert!(
        now.contains("count = 5 },\n    { item = \"item.pie\", count = 2 },\n]\n"),
        "{now}"
    );
    // The element goes with the comment over it.
    doc.set(
        "shop.stall",
        &[Step::Field("stock".into()), Step::At(1)],
        None,
        false,
    )
    .unwrap();
    let now = text(&doc, "data/shops.toml");
    assert!(
        !now.contains("good wood") && now.contains("# always"),
        "{now}"
    );
}

#[test]
fn a_long_list_breaks_over_lines_and_joins_again() {
    let dir = content();
    let mut doc = open(&dir);
    let long = "a rather long option that takes up its room";
    for i in 0..3 {
        doc.insert("item.plank", &field("actions"), i, &long.into(), false)
            .unwrap();
    }
    let now = text(&doc, "data/items/scrap.toml");
    let row = format!("    \"{long}\",\n");
    assert!(
        now.contains(&format!("actions = [\n{}]\n", row.repeat(3))),
        "{now}"
    );
    let last = [Step::Field("actions".into()), Step::At(2)];
    doc.set("item.plank", &last, None, false).unwrap();
    let now = text(&doc, "data/items/scrap.toml");
    assert!(
        now.contains(&format!("actions = [\"{long}\", \"{long}\"]\n")),
        "{now}"
    );
}

#[test]
fn what_is_added_stands_by_what_it_is_like() {
    let dir = content();
    let mut doc = open(&dir);
    let board = fields("{ name = \"Board\" }");
    let file = "data/items/scrap.toml";
    doc.create("item.board", file, Some("item.plank"), &board)
        .unwrap();
    let copy = "\n[item.board]\nname = \"Board\"\nexamine = \"Wood.\"\ntradeable = true\nvalue = 2\nmodel = \"plank.tscn\"\n";
    let expected = ITEMS.replace("\n# --- Food ---", &format!("{copy}\n# --- Food ---"));
    assert_eq!(text(&doc, file), expected);
    // A comment over a whole section outlives its first definition.
    doc.delete("item.pie").unwrap();
    assert!(
        text(&doc, file).ends_with("\n# --- Food ---\n"),
        "{}",
        text(&doc, file)
    );
    doc.delete("item.scrap").unwrap();
    let now = text(&doc, file);
    assert!(now.contains("# --- Scrap ---\n\n[item.plank]"), "{now}");
    assert!(!now.contains("Bent, but"), "{now}");
    let new = fields("{ name = \"Jar\", examine = \"Glass.\" }");
    doc.create("item.jar", "data/items/glass.toml", None, &new)
        .unwrap();
    assert_eq!(
        text(&doc, "data/items/glass.toml"),
        "[item.jar]\nname = \"Jar\"\nexamine = \"Glass.\"\n"
    );
    for bad in ["item.jar", "item.Jar", "thing.x", "item"] {
        assert!(doc.refuses_name(bad).is_some(), "{bad}");
    }
    let outside = doc.create("item.x", "data/../ids.toml", None, &new);
    assert!(outside.is_err());
    while doc.undo().unwrap().is_some() {}
    assert!(doc.dirty().is_empty() && !doc.contains("item.jar"));
}

#[test]
fn steps_with_headers_are_added_moved_and_removed() {
    let dir = content();
    fs::write(dir.path().join("data/quest.toml"), QUEST).unwrap();
    let mut doc = open(&dir);
    let steps = field("steps");
    let stop = table("{ at = 2, text = \"Stop.\" }");
    doc.insert("quest.errand", &steps, 1, &stop, true).unwrap();
    let middle = "\n[[quest.errand.steps]]\nat = 2\ntext = \"Stop.\"\n";
    let expected = QUEST.replace("text = \"Ask.\"\n", &format!("text = \"Ask.\"\n{middle}"));
    assert_eq!(text(&doc, "data/quest.toml"), expected);
    doc.shift("quest.errand", &steps, 1, 2).unwrap();
    assert_eq!(text(&doc, "data/quest.toml"), format!("{QUEST}{middle}"));
    let log = table("{ from = 1, text = \"Went.\" }");
    doc.insert("quest.errand", &field("log"), 0, &log, true)
        .unwrap();
    let now = text(&doc, "data/quest.toml");
    assert!(
        now.ends_with("\n[[quest.errand.log]]\nfrom = 1\ntext = \"Went.\"\n"),
        "{now}"
    );
    doc.set(
        "quest.errand",
        &[steps[0].clone(), Step::At(2)],
        None,
        false,
    )
    .unwrap();
    assert!(!text(&doc, "data/quest.toml").contains("Stop"));
}

#[test]
fn saving_gives_ids_follows_names_and_puts_ids_away() {
    let dir = content();
    let mut doc = open(&dir);
    let places = doc.rename("item.scrap", "item.junk").unwrap();
    assert_eq!(places, 3); // the shelf and two in the script
    doc.create(
        "item.board",
        "data/items/scrap.toml",
        Some("item.plank"),
        &InlineTable::new(),
    )
    .unwrap();
    doc.delete("item.pie").unwrap();
    let report = doc.save();
    assert!(report.ok, "{report:?}");
    assert_eq!(
        (report.new_ids, report.retired),
        (vec!["item.board".into()], vec!["item.pie".into()])
    );
    let lock = doc.lock().unwrap();
    assert_eq!(
        (lock.id("item.junk"), lock.id("item.board")),
        (Some(1), Some(4))
    );
    let read = |file: &str| fs::read_to_string(dir.path().join(file)).unwrap();
    assert_eq!(
        read("scripts/server/a.luau"),
        "give(\"item.junk\")\ngive('item.junk')\n"
    );
    assert!(read(TYPINGS_FILE).contains("\"item.junk\""));
    assert!(read("data/shops.toml").contains("item.junk"));
    crate::content::Content::load(dir.path()).unwrap();

    // Someone edits the script; undoing the renaming would take their work with it.
    let script = dir.path().join("scripts/server/a.luau");
    let ours = read("scripts/server/a.luau");
    fs::write(&script, "theirs").unwrap();
    doc.undo().unwrap();
    doc.undo().unwrap();
    assert!(doc.undo().unwrap_err().contains("a.luau has changed"));
    fs::write(&script, ours).unwrap();

    // All of it taken back, saved, and the ids are what they were.
    while doc.undo().unwrap().is_some() {}
    let report = doc.save();
    assert!(report.ok, "{report:?}");
    assert_eq!(read("data/items/scrap.toml"), ITEMS);
    let lock = doc.lock().unwrap();
    assert_eq!(
        (lock.id("item.scrap"), lock.id("item.pie")),
        (Some(1), Some(3))
    );
    crate::content::Content::load(dir.path()).unwrap();
}

#[test]
fn nothing_broken_or_overwritten_is_saved() {
    let dir = content();
    let mut doc = open(&dir);
    doc.set(
        "npc.bel",
        &field("shop"),
        Some(&"shop.nowhere".into()),
        false,
    )
    .unwrap();
    let report = doc.save();
    assert!(!report.ok && report.written.is_empty());
    assert_eq!(report.problems, doc.problems());
    assert_eq!(
        (report.problems[0].line, report.problems[0].key.as_deref()),
        (Some(6), Some("npc.bel"))
    );
    doc.undo().unwrap();

    doc.set("item.pie", &field("heal"), Some(&9.into()), false)
        .unwrap();
    let path = dir.path().join("data/items/scrap.toml");
    let theirs = ITEMS.replace("Wood.", "Oak.");
    fs::write(&path, &theirs).unwrap();
    let report = doc.save();
    assert_eq!(report.conflicts, ["data/items/scrap.toml"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    doc.take_disk("data/items/scrap.toml").unwrap();
    assert!(doc.dirty().is_empty());
    assert_eq!(text(&doc, "data/items/scrap.toml"), theirs);
    // One that is not edited here is simply read again.
    fs::write(&path, ITEMS).unwrap();
    assert_eq!(doc.refresh().unwrap(), ["data/items/scrap.toml"]);
    assert_eq!(text(&doc, "data/items/scrap.toml"), ITEMS);
}

#[test]
fn unsaved_work_comes_back_after_a_crash() {
    let dir = content();
    let kept = tempfile::tempdir().unwrap();
    let mut doc = open(&dir);
    doc.set_recovery_dir(kept.path());
    assert!(doc.recovery().is_none());
    doc.rename("item.scrap", "item.junk").unwrap();
    drop(doc);

    let mut doc = open(&dir);
    doc.set_recovery_dir(kept.path());
    let left = doc.recovery().unwrap();
    assert_eq!(
        left.files,
        [
            "data/items/scrap.toml",
            "data/shops.toml",
            "scripts/server/a.luau"
        ]
    );
    assert!(!left.stale);
    doc.recover().unwrap();
    assert!(doc.contains("item.junk"));
    assert!(doc.save().ok);
    assert_eq!(doc.lock().unwrap().id("item.junk"), Some(1));
    let mut again = open(&dir);
    again.set_recovery_dir(kept.path());
    assert!(again.recovery().is_none());

    // Made from a file that has since changed: it comes back, but does not go over the other's work unasked.
    doc.set("item.pie", &field("heal"), Some(&9.into()), false)
        .unwrap();
    drop(doc);
    let path = dir.path().join("data/items/scrap.toml");
    let theirs = fs::read_to_string(&path).unwrap().replace("Wood.", "Oak.");
    fs::write(&path, &theirs).unwrap();
    let mut doc = open(&dir);
    doc.set_recovery_dir(kept.path());
    assert!(doc.recovery().unwrap().stale);
    doc.recover().unwrap();
    assert_eq!(doc.save().conflicts, ["data/items/scrap.toml"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
}

#[test]
fn what_uses_a_thing_is_found() {
    let dir = content();
    let doc = open(&dir);
    let uses = doc.uses("item.scrap").unwrap();
    let found: Vec<(Option<&str>, &str, u32, u32)> = uses
        .iter()
        .map(|u| (u.key.as_deref(), u.file.as_str(), u.line, u.count))
        .collect();
    assert_eq!(
        found,
        [
            (Some("shop.stall"), "data/shops.toml", 11, 1),
            (None, "scripts/server/a.luau", 1, 2)
        ]
    );
    assert_eq!(doc.uses("npc.bel").unwrap()[0].file, "maps/0_0.toml");
}

/// Printed, not judged: `cargo test -p shared --profile dev -- --ignored data_costs --nocapture`.
#[test]
#[ignore = "timing"]
fn data_costs() {
    let start = std::time::Instant::now();
    let mut doc = shipped();
    println!("open {:?}", start.elapsed());
    let start = std::time::Instant::now();
    doc.set("object.crate", &field("name"), Some(&"Crate!".into()), true)
        .unwrap();
    println!("one field {:?}", start.elapsed());
    let start = std::time::Instant::now();
    println!("problems {} {:?}", doc.problems().len(), start.elapsed());
    let start = std::time::Instant::now();
    println!(
        "uses {} {:?}",
        doc.uses("object.crate").unwrap().len(),
        start.elapsed()
    );
}

#[test]
fn a_script_is_edited_with_the_data_and_never_over_someone_elses() {
    const FILE: &str = "scripts/server/pie.luau";
    let dir = content();
    let path = dir.path().join(FILE);
    let mut doc = open(&dir);
    assert_eq!(doc.script(FILE).unwrap(), None);
    for text in ["say", "say(", "say(\"TODO: hi\")\n"] {
        doc.set_script(FILE, text, true).unwrap();
    }
    assert!(doc.problems().iter().any(|p| p.file == FILE && !p.error));
    assert_eq!(doc.dirty(), [FILE]);
    assert!(doc.scripts().unwrap().contains(&FILE.to_string()));
    doc.undo().unwrap();
    assert_eq!(doc.script(FILE).unwrap(), None, "typing is one step");
    doc.redo().unwrap();
    let report = doc.save();
    assert!(report.ok, "{report:?}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "say(\"TODO: hi\")\n");

    // Changed elsewhere while it is shown here: what is typed next must not go over it.
    fs::write(&path, "-- theirs\n").unwrap();
    doc.set_script(FILE, "-- mine\n", true).unwrap();
    let report = doc.save();
    assert!(!report.ok);
    assert_eq!(report.conflicts, [FILE]);
    assert_eq!(fs::read_to_string(&path).unwrap(), "-- theirs\n");
    doc.take_disk(FILE).unwrap();
    fs::write(&path, "-- theirs again\n").unwrap();
    assert_eq!(doc.refresh().unwrap(), [FILE]);
    assert_eq!(doc.script(FILE).unwrap().unwrap(), "-- theirs again\n");

    for bad in [
        "scripts/server/../x.luau",
        "scripts/types/server.d.luau",
        "data/a.toml",
        "scripts/server/.luau",
    ] {
        assert!(doc.set_script(bad, "", false).is_err(), "{bad}");
    }
}

#[test]
fn a_problem_names_the_line_of_what_is_wrong_and_what_was_meant() {
    let dir = content();
    let mut doc = open(&dir);
    let path = [
        Step::Field("stock".into()),
        Step::At(1),
        Step::Field("item".into()),
    ];
    doc.set("shop.stall", &path, Some(&"item.plnak".into()), false)
        .unwrap();
    let problems = doc.problems();
    let wrong = problems.iter().find(|p| p.error).unwrap();
    assert!(
        wrong.message.contains("did you mean item.plank?"),
        "{wrong:?}"
    );
    let text = text(&doc, &wrong.file);
    let line = usize::try_from(wrong.line.unwrap()).unwrap();
    assert!(
        text.lines().nth(line - 1).unwrap().contains("item.plnak"),
        "{wrong:?}"
    );
}

#[test]
fn a_thing_is_found_on_the_maps_and_their_levels() {
    let dir = content();
    let maps = dir.path().join("maps");
    fs::create_dir_all(&maps).unwrap();
    let one = |x: i32| format!("[[npc]]\nkey = \"npc.bel\"\nx = {x}\ny = 4\n");
    fs::write(
        maps.join("0_0.toml"),
        one(3) + "[[npc]]\nkey = \"npc.other\"\nx = 1\ny = 1\n",
    )
    .unwrap();
    fs::write(maps.join("0_0.L-1.toml"), one(9)).unwrap();
    let mut found = open(&dir).places("npc.bel").unwrap();
    found.sort_unstable();
    assert_eq!(found, [(3, 4, 0), (9, 4, -1)]);
}
