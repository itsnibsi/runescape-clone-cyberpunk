//! Edits keep every byte and comment they are not about, and leave the file as `taplo fmt` would have it.

use super::*;
use crate::content::load_defs;
use crate::data_edit::{Step, Value};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

const TOP: &str = r#"# A window for the tests.

[window.pack]
title = "Pack"
place = "dock"
icon = "inventory"
min = [160, 100]
home = [0, 0, 212, 328]
root = "frame"

[window.pack.node]
# All of it.
frame = { type = "column", gap = "gap", children = ["head", "find", "pages"] } # the root

# --- The top ---

# What it is called.
head = { type = "label", text = "Pack" }
find = { type = "field", text = "Search" } # to look for things
# --- The rest ---

pages = { type = "tabs", pages = ["bag", "words"], titles = ["Bag", "Words"] }
many = { type = "amount", text = "Amount", choices = [1, 5] }
words = { type = "column", children = ["many"] }

# What is carried.
[window.pack.node.bag]
type = "slots"
bind = "inventory.slots" # the server's
cell = 40
across = 4
rows = 7
search = "find"
menu = [
    # Into the bank.
    { verb = "Deposit", intent = "deposit", amounts = "many", first_when_shown = "words" },
    { do = "examine" },
]
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../content")
}

/// The shipped content, with the test's window beside the shipped ones.
fn content() -> TempDir {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let to = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy(&entry.path(), &to);
            } else {
                fs::copy(entry.path(), to).unwrap();
            }
        }
    }
    let dir = tempfile::tempdir().unwrap();
    copy(&root().join("data"), &dir.path().join("data"));
    copy(&root().join("ui"), &dir.path().join("ui"));
    fs::write(dir.path().join("ui/pack.toml"), TOP).unwrap();
    dir
}

fn open(dir: &TempDir) -> UiDocument {
    UiDocument::open(dir.path()).unwrap()
}

fn text(doc: &UiDocument, file: &str) -> String {
    let texts = doc.texts();
    let found = texts.iter().find(|(name, _)| *name == file);
    found.unwrap_or_else(|| panic!("no {file}")).1.to_string()
}

fn pack(doc: &UiDocument) -> String {
    text(doc, "ui/pack.toml")
}

fn read(doc: &UiDocument) -> Ui {
    let defs = load_defs(&root()).unwrap();
    load_ui_texts(&doc.texts(), &defs.containers).unwrap_or_else(|e| panic!("{e:#?}"))
}

fn path(steps: &str) -> Vec<Step> {
    let step = |s: &str| s.parse().map_or_else(|_| Step::Field(s.into()), Step::At);
    steps.split('.').map(step).collect()
}

/// The text as `taplo fmt` would have it, where there is a `taplo`.
fn assert_formatted(text: &str) {
    let config = root().join("../taplo.toml");
    let child = Command::new("taplo")
        .args(["fmt", "--config"])
        .arg(config)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        eprintln!("no taplo: the layout was not compared");
        return;
    };
    let mut input = child.stdin.take().unwrap();
    input.write_all(text.as_bytes()).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "taplo refused:\n{text}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), text);
}

fn comments(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .lines()
        .filter_map(|line| Some(&line[line.find("# ")?..]))
        .collect();
    found.sort_unstable();
    found.dedup(); // one in a copied menu is copied too
    found
}

/// Every place in a value that can be set by itself.
fn places(value: &Value, at: &[Step], out: &mut Vec<(Vec<Step>, Value)>) {
    if let Some(table) = value.as_inline_table() {
        for (name, value) in table {
            places(value, &[at, &[Step::Field(name.into())]].concat(), out);
        }
        return;
    }
    if let Some(list) = value.as_array() {
        for (i, value) in list.iter().enumerate() {
            places(value, &[at, &[Step::At(i)]].concat(), out);
        }
    }
    out.push((at.to_vec(), value.clone()));
}

#[test]
fn setting_everything_to_what_it_is_changes_no_byte() {
    let dir = content();
    let mut doc = open(&dir);
    let before: Vec<(String, String)> = doc
        .texts()
        .iter()
        .map(|(f, t)| (f.to_string(), t.to_string()))
        .collect();
    let mut count = 0;
    for (owner, _) in doc.owners() {
        let mut all = Vec::new();
        places(&doc.value(&owner).unwrap(), &[], &mut all);
        for (path, value) in all {
            // A list with comments in it is only ever changed a place at a time.
            if owner == "window.pack" && path.last() == Some(&Step::Field("menu".into())) {
                continue;
            }
            doc.set(&owner, &path, Some(&value), false).unwrap();
            count += 1;
        }
    }
    assert!(count > 400, "only {count} places");
    for (file, text_before) in before {
        assert_eq!(text(&doc, &file), text_before);
    }
    assert!(doc.dirty().is_empty());
    assert_eq!(doc.undo_label(), None);
}

/// Do something to the pack; the result must read, be laid out well and be undone to the byte.
fn after(lost: &[&str], work: impl FnOnce(&mut UiDocument)) -> (Window, String) {
    let dir = content();
    let mut doc = open(&dir);
    work(&mut doc);
    let now = pack(&doc);
    assert_formatted(&now);
    let window = read(&doc).windows["pack"].clone();
    let mut wanted = comments(TOP);
    wanted.retain(|c| !lost.contains(c));
    assert_eq!(comments(&now), wanted, "{now}");
    while doc.undo().unwrap().is_some() {}
    assert_eq!(pack(&doc), TOP);
    while doc.redo().unwrap().is_some() {}
    assert_eq!(pack(&doc), now);
    let saved = doc.save();
    assert!(saved.ok, "{saved:?}");
    let on_disk = fs::read_to_string(dir.path().join("ui/pack.toml")).unwrap();
    assert_eq!(on_disk, now);
    (window, now)
}

fn inside(window: &Window, name: &str) -> Vec<String> {
    match &window.nodes[name].widget {
        Widget::Row { children, .. }
        | Widget::Column { children, .. }
        | Widget::Panel { children, .. } => children.clone(),
        Widget::Tabs { pages, .. } => pages.iter().map(|(p, t)| format!("{p}={t}")).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_part_of_every_type_can_be_added() {
    for kind in [
        "row",
        "column",
        "panel",
        "tabs",
        "label",
        "button",
        "field",
        "amount",
        "slots",
        "separator",
        "price",
        "quantity",
    ] {
        let (window, now) = after(&[], |doc| {
            assert_eq!(doc.add("pack", kind, "frame", 1).unwrap(), kind);
        });
        assert_eq!(inside(&window, "frame"), ["head", kind, "find", "pages"]);
        // Only slots, for their menu, get a table.
        assert_eq!(
            now.contains(&format!("[window.pack.node.{kind}]")),
            kind == "slots"
        );
    }
    let (window, _) = after(&[], |doc| {
        assert_eq!(doc.add("pack", "label", "pages", 9).unwrap(), "label");
        assert_eq!(doc.add("pack", "label", "words", 0).unwrap(), "label_2");
    });
    assert_eq!(
        inside(&window, "pages"),
        ["bag=Bag", "words=Words", "label=Label"]
    );
    assert_eq!(inside(&window, "words"), ["label_2", "many"]);
}

#[test]
fn a_part_goes_with_all_in_it_and_what_spoke_of_it_is_mended() {
    let lost = ["# to look for things"];
    let (window, now) = after(&lost, |doc| doc.remove("pack", "find").unwrap());
    let Widget::Slots(bag) = &window.nodes["bag"].widget else {
        panic!()
    };
    assert_eq!(bag.search, None);
    assert!(now.contains("# --- The rest ---\n\npages ="), "{now}");

    // The heading of the section stays, over what is next.
    let (_, now) = after(&["# What it is called."], |doc| {
        doc.remove("pack", "head").unwrap();
    });
    assert!(now.contains("# --- The top ---\n\nfind ="), "{now}");

    let lost = ["# What is carried.", "# the server's", "# Into the bank."];
    let (window, _) = after(&lost, |doc| doc.remove("pack", "bag").unwrap());
    assert_eq!(inside(&window, "pages"), ["words=Words"]);

    // A page takes the amount in it along, which the slots need: that is said, and not saved.
    let dir = content();
    let mut doc = open(&dir);
    doc.remove("pack", "words").unwrap();
    assert!(!pack(&doc).contains("many"), "{}", pack(&doc));
    let problems = doc.problems();
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("needs `amounts`"))
    );
    assert!(
        problems
            .iter()
            .all(|p| p.line.is_some() && p.file == "ui/pack.toml")
    );
    let saved = doc.save();
    assert!(!saved.ok && saved.problems == problems);
    assert_eq!(
        fs::read_to_string(dir.path().join("ui/pack.toml")).unwrap(),
        TOP
    );
    assert!(
        doc.remove("pack", "frame")
            .unwrap_err()
            .contains("whole window")
    );
}

#[test]
fn a_part_can_be_moved() {
    let (window, _) = after(&[], |doc| doc.move_to("pack", "head", "frame", 3).unwrap());
    assert_eq!(inside(&window, "frame"), ["find", "pages", "head"]);
    let (window, _) = after(&[], |doc| doc.move_to("pack", "pages", "frame", 1).unwrap());
    assert_eq!(inside(&window, "frame"), ["head", "pages", "find"]);
    let (window, _) = after(&[], |doc| doc.move_to("pack", "bag", "pages", 2).unwrap());
    assert_eq!(inside(&window, "pages"), ["words=Words", "bag=Bag"]);
    let (window, _) = after(&[], |doc| doc.move_to("pack", "find", "words", 0).unwrap());
    assert_eq!(inside(&window, "words"), ["find", "many"]);
    let (window, _) = after(&[], |doc| doc.move_to("pack", "head", "pages", 0).unwrap());
    assert_eq!(
        inside(&window, "pages"),
        ["head=Head", "bag=Bag", "words=Words"]
    );

    let dir = content();
    let mut doc = open(&dir);
    for (name, parent, why) in [
        ("pages", "words", "inside itself"),
        ("pages", "pages", "inside itself"),
        ("frame", "words", "inside itself"),
        ("head", "find", "nothing goes inside"),
        ("nobody", "frame", "no node"),
        ("head", "nobody", "no node"),
    ] {
        let said = doc.move_to("pack", name, parent, 0).unwrap_err();
        assert!(said.contains(why), "{name} into {parent}: {said}");
    }
    doc.move_to("pack", "head", "frame", 1).unwrap(); // where it is
    assert_eq!(doc.undo_label(), None);
}

#[test]
fn a_part_can_be_renamed_wherever_it_is_named() {
    let (window, now) = after(&[], |doc| {
        doc.rename("pack", "find", "look_for").unwrap();
        doc.rename("pack", "many", "how_many").unwrap();
        doc.rename("pack", "words", "text").unwrap();
        doc.rename("pack", "bag", "carried").unwrap();
        doc.rename("pack", "frame", "all").unwrap();
    });
    assert_eq!(window.root, "all");
    let Widget::Slots(bag) = &window.nodes["carried"].widget else {
        panic!()
    };
    assert_eq!(bag.search.as_deref(), Some("look_for"));
    assert_eq!(bag.menu[0].amounts.as_deref(), Some("how_many"));
    assert_eq!(bag.menu[0].first_when_shown.as_deref(), Some("text"));
    // Words that happen to be the same stay.
    assert!(now.contains("titles = [\"Bag\", \"Words\"]"));
    let dir = content();
    let mut doc = open(&dir);
    assert!(doc.rename("pack", "find", "head").is_err());
    assert!(doc.rename("pack", "find", "Two words").is_err());
    assert!(doc.rename("pack", "nobody", "x").is_err());
}

#[test]
fn a_part_can_be_copied_and_wrapped() {
    let (window, _) = after(&[], |doc| {
        assert_eq!(doc.duplicate("pack", "pages").unwrap(), "pages_2");
    });
    assert_eq!(
        inside(&window, "frame"),
        ["head", "find", "pages", "pages_2"]
    );
    assert_eq!(inside(&window, "pages_2"), ["bag_2=Bag", "words_2=Words"]);
    assert_eq!(inside(&window, "words_2"), ["many_2"]);
    let Widget::Slots(bag) = &window.nodes["bag_2"].widget else {
        panic!()
    };
    // What is copied along is meant in the copy; what is not stays the same one.
    assert_eq!(bag.menu[0].amounts.as_deref(), Some("many_2"));
    assert_eq!(bag.menu[0].first_when_shown.as_deref(), Some("words_2"));
    assert_eq!(bag.search.as_deref(), Some("find"));

    let (window, _) = after(&[], |doc| {
        doc.set(
            "window.pack",
            &path("node.find.width"),
            Some(&"fill".into()),
            false,
        )
        .unwrap();
        assert_eq!(doc.wrap("pack", "find", "row").unwrap(), "row");
        assert_eq!(doc.wrap("pack", "frame", "panel").unwrap(), "panel");
    });
    assert_eq!(window.root, "panel");
    assert_eq!(inside(&window, "frame"), ["head", "row", "pages"]);
    assert_eq!(window.nodes["row"].width, Size::Fill);
}

#[test]
fn a_line_that_grows_too_long_becomes_a_table() {
    let long = "Look for anything that is carried, by its name or a part of it, however it is written down";
    let (window, now) = after(&[], |doc| {
        let at = path("node.find.text");
        for end in [20, 60, long.len()] {
            let text = Value::from(&long[..end]);
            doc.set("window.pack", &at, Some(&text), true).unwrap();
        }
        assert_eq!(doc.undo_label(), Some("Set node.find.text of window.pack"));
    });
    let Widget::Field { hint, .. } = &window.nodes["find"].widget else {
        panic!()
    };
    assert_eq!(hint, long);
    let table = "\n[window.pack.node.find] # to look for things\ntype = \"field\"\n";
    assert!(now.contains(table), "{now}");
}

#[test]
fn a_new_window_is_whole_and_can_be_built_up() {
    let dir = content();
    let mut doc = open(&dir);
    doc.create("notes").unwrap();
    assert!(doc.create("notes").is_err() && doc.create("bank").is_err());
    let list = doc.add("notes", "column", "frame", 0).unwrap();
    for i in 0..12 {
        doc.add("notes", "label", &list, i).unwrap();
    }
    assert_formatted(&text(&doc, "ui/notes.toml"));
    assert_eq!(inside(&read(&doc).windows["notes"], "column").len(), 12);
    let saved = doc.save();
    assert_eq!(saved.written, ["ui/notes.toml"], "{saved:?}");
    while doc.undo().unwrap().is_some() {}
    assert!(doc.file_of("window.notes").is_none());
    assert!(doc.save().ok);
    assert!(!dir.path().join("ui/notes.toml").exists());
}

#[test]
fn the_look_can_be_edited() {
    let dir = content();
    let mut doc = open(&dir);
    let was = text(&doc, "ui/base.toml");
    let red = Value::from("#ff5a3a");
    doc.set("theme.base", &path("color.amber"), Some(&red), false)
        .unwrap();
    doc.set("theme.base", &path("space.pad"), Some(&20.into()), false)
        .unwrap();
    doc.set(
        "theme.base",
        &path("type.title.size"),
        Some(&20.into()),
        false,
    )
    .unwrap();
    let now = text(&doc, "ui/base.toml");
    assert_formatted(&now);
    assert_eq!(comments(&now), comments(&was));
    let theme = read(&doc).themes.remove("base").unwrap();
    assert_eq!(theme.spaces["pad"], 20);
    doc.set(
        "theme.base",
        &path("color.amber"),
        Some(&"red".into()),
        false,
    )
    .unwrap();
    assert_eq!(doc.problems().len(), 1);
    while doc.undo().unwrap().is_some() {}
    assert_eq!(text(&doc, "ui/base.toml"), was);
}

#[test]
fn nothing_is_lost_or_written_over() {
    let dir = content();
    let kept = tempfile::tempdir().unwrap();
    let mut doc = open(&dir);
    doc.set_recovery_dir(kept.path());
    doc.rename("pack", "find", "look").unwrap();
    let edited = pack(&doc);
    drop(doc);

    let mut doc = open(&dir);
    doc.set_recovery_dir(kept.path());
    assert_eq!(doc.recovery().unwrap().files, ["ui/pack.toml"]);
    doc.recover().unwrap();
    assert_eq!(pack(&doc), edited);

    let theirs = TOP.replace("\"Pack\"\nplace", "\"Theirs\"\nplace");
    fs::write(dir.path().join("ui/pack.toml"), &theirs).unwrap();
    assert_eq!(doc.refresh().unwrap(), Vec::<String>::new());
    let saved = doc.save();
    assert_eq!(saved.conflicts, ["ui/pack.toml"]);
    let on_disk = fs::read_to_string(dir.path().join("ui/pack.toml")).unwrap();
    assert_eq!(on_disk, theirs);
    doc.take_disk("ui/pack.toml").unwrap();
    assert_eq!(pack(&doc), theirs);
    fs::write(dir.path().join("ui/pack.toml"), TOP).unwrap();
    assert_eq!(doc.refresh().unwrap(), ["ui/pack.toml"]);
}

/// A window with `wrong` written over `right`, opened.
fn with(right: &str, wrong: &str) -> (TempDir, UiDocument) {
    let dir = content();
    assert!(TOP.contains(right));
    let text = TOP.replacen(right, wrong, 1);
    fs::write(dir.path().join("ui/pack.toml"), text).unwrap();
    let doc = open(&dir);
    (dir, doc)
}

#[test]
fn a_part_that_is_nowhere_can_be_hung_back_in() {
    let (_dir, mut doc) = with("\"head\", \"find\", \"pages\"", "\"head\", \"pages\"");
    doc.rename("pack", "find", "seek").unwrap();
    assert!(pack(&doc).contains("root = \"frame\""));
    assert!(doc.wrap("pack", "seek", "row").is_err());
    assert!(doc.duplicate("pack", "seek").is_err());
    assert!(!doc.problems().is_empty());
    doc.move_to("pack", "seek", "frame", 1).unwrap();
    assert_eq!(
        inside(&read(&doc).windows["pack"], "frame"),
        ["head", "seek", "pages"]
    );
}

#[test]
fn a_part_listed_twice_goes_and_is_renamed_everywhere() {
    let twice = "\"head\", \"find\", \"find\", \"pages\"";
    let once = "\"head\", \"find\", \"pages\"";
    let (_dir, mut doc) = with(once, twice);
    doc.rename("pack", "find", "seek").unwrap();
    assert!(!pack(&doc).contains("\"find\""), "{}", pack(&doc));
    doc.move_to("pack", "seek", "frame", 4).unwrap();
    assert_eq!(
        inside(&read(&doc).windows["pack"], "frame"),
        ["head", "pages", "seek"]
    );
    let (_dir, mut doc) = with(once, twice);
    doc.remove("pack", "find").unwrap();
    assert_eq!(
        inside(&read(&doc).windows["pack"], "frame"),
        ["head", "pages"]
    );
    // One in a part that goes and in one that stays.
    let (_dir, mut doc) = with(once, "\"head\", \"find\", \"many\", \"pages\"");
    doc.remove("pack", "pages").unwrap();
    assert_eq!(
        inside(&read(&doc).windows["pack"], "frame"),
        ["head", "find"]
    );
}

#[test]
fn comments_in_a_list_go_where_their_part_goes() {
    let list = "[\n    \"head\", # the top\n    # over it\n    \"find\",\n    \"pages\",\n]";
    let once = "[\"head\", \"find\", \"pages\"]";
    let (_dir, mut doc) = with(
        &format!("frame = {{ type = \"column\", gap = \"gap\", children = {once} }}"),
        &format!("frame.type = \"column\"\nframe.children = {list}"),
    );
    doc.move_to("pack", "head", "frame", 2).unwrap();
    doc.move_to("pack", "find", "words", 0).unwrap();
    let now = pack(&doc);
    for said in ["\"head\", # the top", "# over it\nfind = "] {
        assert!(now.contains(said), "{said}:\n{now}");
    }
    // Written in pieces, it cannot be renamed by its first piece only.
    let before = pack(&doc);
    assert!(
        doc.rename("pack", "frame", "all")
            .unwrap_err()
            .contains("in pieces")
    );
    assert_eq!(pack(&doc), before);
}

#[test]
fn a_new_window_does_not_take_the_place_of_a_file_made_meanwhile() {
    let dir = content();
    let mut doc = open(&dir);
    fs::write(dir.path().join("ui/notes.toml"), "# mine\n").unwrap();
    assert!(doc.create("notes").is_err());
}

#[test]
fn a_key_takes_the_place_of_the_one_it_cannot_stand_beside() {
    let (window, now) = after(&[], |doc| {
        let button = doc.add("pack", "button", "frame", 0).unwrap();
        let mut set = |at: &str, value: Value| {
            doc.set("window.pack", &path(at), Some(&value), false)
                .unwrap();
        };
        set(&format!("node.{button}.icon"), "close".into());
        set("node.bag.menu.0.do", "examine".into());
        set("node.bag.menu.0.first_when_shown", "words".into());
        set("node.bag.menu.0", "{ do = \"use\" }".parse().unwrap());
        set("node.bag.across", "auto".into());
    });
    assert!(matches!(
        &window.nodes["button"].widget,
        Widget::Button { text: None, .. }
    ));
    let Widget::Slots(bag) = &window.nodes["bag"].widget else {
        panic!()
    };
    assert_eq!(bag.across, Across::Auto);
    assert_eq!(bag.menu[0].press, Press::Do(Action::Use));
    assert!(!now.contains("rows ="));
}

/// What the editor's form offers is what the loader takes.
#[test]
fn the_keys_of_every_type_are_the_loaders() {
    let dir = content();
    for kind in node_types() {
        for (key, must) in node_keys(kind) {
            if key == "rows" {
                continue; // only beside a number `across`
            }
            let mut doc = open(&dir);
            let name = doc.add("pack", kind, "frame", 0).unwrap();
            doc.set(
                "window.pack",
                &path(&format!("node.{name}.{key}")),
                None,
                false,
            )
            .unwrap();
            let missing = doc
                .problems()
                .iter()
                .any(|p| p.message == format!("`{key}` is missing"));
            assert_eq!(missing, must, "{kind}.{key}: {:?}", doc.problems());
        }
    }
    assert_eq!(
        intents_for("menu", "equipment.slots"),
        ["unequip", "deposit_worn"]
    );
    assert_eq!(intents_for("drag", "equipment.slots"), [""; 0]);
}
