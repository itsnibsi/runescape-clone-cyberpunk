//! The shipped files read, and every rule of the format is refused by name and line when broken.

use super::*;
use crate::content::{ContainerDef, ContentError, load_defs};
use std::path::Path;

const BANK: &str = include_str!("../../../content/ui/bank.toml");
const INVENTORY: &str = include_str!("../../../content/ui/inventory.toml");
const BASE_THEME: &str = include_str!("../../../content/ui/base.toml");

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../content")
}

fn containers() -> BTreeMap<String, ContainerDef> {
    load_defs(&root()).unwrap().containers
}

fn load(files: &[(&str, &str)]) -> Result<Ui, Vec<ContentError>> {
    load_ui_texts(files, &containers())
}

fn shipped() -> Ui {
    load_ui(&root(), &containers()).unwrap_or_else(|e| panic!("{e:#?}"))
}

/// What is said when `old` is `new` in one of the shipped files.
fn broken(file: &str, old: &str, new: &str) -> Vec<ContentError> {
    let mut found = false;
    let files = [
        ("ui/bank.toml", BANK),
        ("ui/base.toml", BASE_THEME),
        ("ui/inventory.toml", INVENTORY),
    ]
    .map(|(name, text)| {
        let text = text.replace("\r\n", "\n");
        if name != file {
            return (name, text);
        }
        assert_eq!(
            text.matches(old).count(),
            1,
            "{old:?} is not in {file} once"
        );
        found = true;
        (name, text.replace(old, new))
    });
    assert!(found, "{file}");
    let files = files.each_ref().map(|(name, text)| (*name, text.as_str()));
    load(&files).expect_err(new)
}

/// One problem, whose line holds `on` and whose words hold `says`.
fn refused(file: &str, old: &str, new: &str, on: &str, says: &str) {
    let errors = broken(file, old, new);
    assert_eq!(errors.len(), 1, "{new}: {errors:#?}");
    let error = &errors[0];
    assert!(error.message.contains(says), "{new}: {error}");
    let text = match file {
        "ui/bank.toml" => BANK,
        "ui/base.toml" => BASE_THEME,
        _ => INVENTORY,
    };
    let text = text.replace("\r\n", "\n").replace(old, new);
    let line = error.line.expect("a line") as usize;
    let shown = text.lines().nth(line - 1).unwrap_or_default();
    assert!(shown.contains(on), "{error}\nis at: {shown}");
}

fn bank(old: &str, new: &str, on: &str, says: &str) {
    refused("ui/bank.toml", old, new, on, says);
}

fn base(old: &str, new: &str, on: &str, says: &str) {
    refused("ui/base.toml", old, new, on, says);
}

fn inventory(old: &str, new: &str, on: &str, says: &str) {
    refused("ui/inventory.toml", old, new, on, says);
}

#[test]
fn the_shipped_bank_reads_as_it_is_written() {
    let ui = shipped();
    let bank = &ui.windows["bank"];
    assert_eq!(
        bank.place,
        Place::Center {
            opens: Event::Bank,
            on_close: Intent::BankClose,
            suspends: vec!["inventory".into(), "equipment".into()],
        }
    );
    let Widget::Slots(stored) = &bank.nodes["stored"].widget else {
        panic!("stored is not slots");
    };
    assert_eq!(
        stored.across,
        Across::Fixed {
            across: 12,
            rows: 8
        }
    );
    assert_eq!(stored.menu.len(), 4);
    assert_eq!(stored.menu[1].first_when_shown.as_deref(), Some("gear"));
    assert_eq!(bank.nodes["stored"].height, Size::Fill);
    assert_eq!(bank.nodes["shut"].style, "button");
    let Widget::Slots(gear) = &bank.nodes["gear"].widget else {
        panic!("gear is not slots");
    };
    let Across::Places(places) = &gear.across else {
        panic!("gear has no places");
    };
    assert_eq!(places.len(), 5);
    assert_eq!(places[0], [None, Some(0), Some(11)]);
}

#[test]
fn the_shipped_theme_is_todays_look() {
    let ui = shipped();
    let base = &ui.themes[BASE];
    assert_eq!(base.colors["bezel_mid"], Color([0x26, 0x23, 0x20, 0xf5]));
    assert_eq!(base.spaces["pad"], 14);
    let button = &base.styles["button"];
    assert_eq!(button.plain.padding, Some(Padding { x: 8, y: 8 }));
    assert_eq!(
        button.states[&State::Hover].color,
        Some(base.colors["amber"])
    );
    assert_eq!(base.frames["window"].len(), 3);
    assert!(base.frames["window"][1].fades);
    // A space's name stands for its points.
    assert_eq!(
        base.styles["card"].plain.padding,
        Some(Padding { x: 8, y: 8 })
    );
}

#[test]
fn every_widget_reads() {
    let ui = shipped();
    let mut seen: Vec<&str> = ui.windows["bank"]
        .nodes
        .values()
        .map(|n| match n.widget {
            Widget::Row { .. } => "row",
            Widget::Column { .. } => "column",
            Widget::Panel { .. } => "panel",
            Widget::Tabs { .. } => "tabs",
            Widget::Label { .. } => "label",
            Widget::Button { .. } => "button",
            Widget::Field { .. } => "field",
            Widget::Amount { .. } => "amount",
            Widget::Slots(_) => "slots",
        })
        .collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 9, "{seen:?}");
}

#[test]
fn the_order_things_are_written_in_does_not_matter() {
    let ui = shipped();
    // The nodes of the bank the other way round, and the files too.
    let (head, nodes) = BANK.split_once("[window.bank.node]\n").unwrap();
    let (inline, tables) = nodes.split_once("\n\n").unwrap();
    let turned: Vec<&str> = inline.lines().rev().collect();
    let text = format!(
        "{head}[window.bank.node]\n{}\n\n{tables}",
        turned.join("\n")
    );
    assert_ne!(text, BANK);
    let again = load(&[
        ("ui/z.toml", &text),
        ("ui/b.toml", INVENTORY),
        ("ui/a.toml", BASE_THEME),
    ]);
    assert_eq!(again.unwrap(), ui);
}

#[test]
fn no_interface_files_is_no_interface() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(load_ui(empty.path(), &containers()).unwrap(), Ui::default());
}

#[test]
fn broken_toml_is_named_by_line() {
    let errors = broken("ui/bank.toml", "gap = \"pad\"", "gap = pad");
    assert_eq!(errors.len(), 1);
    assert!(errors[0].line.is_some(), "{}", errors[0]);
}

#[test]
fn keys_that_do_not_belong_are_refused() {
    bank(
        "heading = { ",
        "heading = { cell = 40, ",
        "heading",
        "`cell` is not a key of `label`",
    );
    bank(
        "clear = true",
        "claer = true",
        "search =",
        "did you mean clear?",
    );
    bank(
        "type = \"tabs\"",
        "type = \"tab\"",
        "pages =",
        "unknown variant `tab`",
    );
    bank(
        "cell = 48",
        "cell = \"wide\"",
        "cell = \"wide\"",
        "invalid type",
    );
    bank(
        "opens = \"bank\"",
        "opens = \"bank\"\ntitle = \"Bank\"",
        "title",
        "not a key of a centered window",
    );
    inventory(
        "icon =",
        "opens = \"bank\"\nicon =",
        "opens",
        "not a key of a dock window",
    );
    inventory(
        "place = \"dock\"\n",
        "place = \"dock\"\ncolour = 1\n",
        "colour",
        "not a key of a window",
    );
}

#[test]
fn what_a_window_needs_is_asked_for() {
    bank(
        "on_close = \"bank_close\"\n",
        "",
        "[window.bank",
        "`on_close` is missing",
    );
    inventory(
        "root = \"bag\"\n",
        "",
        "[window.inventory",
        "`root` is missing",
    );
    inventory(
        "title = \"Inventory\"",
        "title = \" \"",
        "title",
        "is empty",
    );
    inventory("212, 328", "100, 328", "home", "smaller than `min`");
    inventory(
        "min = [160, 100]",
        "min = [160, 100]\nmax = [150, 400]",
        "max",
        "smaller than `min`",
    );
    bank(
        "on_close = \"bank_close\"",
        "on_close = \"deposit_all\"",
        "on_close",
        "closing a window",
    );
}

#[test]
fn a_window_is_one_tree() {
    bank(
        "root = \"frame\"",
        "root = \"fram\"",
        "root",
        "did you mean frame?",
    );
    bank(
        "children = [\"heading\", \"shut\"]",
        "children = [\"heading\"]",
        "shut =",
        "never shown",
    );
    bank(
        "children = [\"heading\", \"shut\"]",
        "children = [\"heading\", \"shut\", \"picks\"]",
        "",
        "already somewhere else",
    );
    bank(
        "children = [\"head\", \"body\"]",
        "children = [\"head\", \"body\", \"foot\"]",
        "frame =",
        "no node `foot`",
    );
}

#[test]
fn a_window_in_its_own_tail_is_refused_and_does_not_hang() {
    let errors = broken(
        "ui/bank.toml",
        "children = [\"pages\", \"bank_all\"]",
        "children = [\"pages\", \"bank_all\", \"body\"]",
    );
    assert!(errors[0].message.contains("already somewhere else"));
}

#[test]
fn buttons_do_one_thing() {
    bank(
        "icon = \"close\", ",
        "icon = \"close\", text = \"x\", ",
        "shut",
        "either `text` or `icon`",
    );
    bank(
        "do = \"close\" }",
        "do = \"examine\" }",
        "shut",
        "only do `close`",
    );
    bank(
        "intent = \"deposit_all\"",
        "intent = \"withdraw\"",
        "bank_all",
        "cannot be sent by a button",
    );
    bank(
        ", worn_when_shown = \"gear\"",
        "",
        "bank_all",
        "`worn_when_shown` is missing",
    );
    bank(
        "worn_when_shown = \"gear\"",
        "worn_when_shown = \"gera\"",
        "bank_all",
        "did you mean gear?",
    );
}

#[test]
fn slots_are_laid_out_one_way() {
    bank(
        "across = 12\nrows = 8",
        "across = 12",
        "stored",
        "`rows` is missing",
    );
    bank(
        "cell = 48",
        "cell = 48\nacross = 4",
        "gear",
        "either `across` or `places`",
    );
    bank(
        "cell = 48",
        "cell = 48\nflush = true",
        "flush",
        "does not go with `places`",
    );
    bank(
        "cell = 48",
        "cell = 48\nsearch = \"search\"",
        "search",
        "does not go with `places`",
    );
    bank(
        "[1, 5, 10, \"all\"]",
        "[1, 5, 5, \"all\"]",
        "picks",
        "there twice",
    );
    bank(
        "body = { type = \"row\",",
        "body = { type = \"row\", style = \"card\",",
        "body",
        "`style` is not a key of `row`",
    );
    inventory(
        "across = \"auto\"",
        "across = \"auto\"\nrows = 4",
        "rows",
        "a number `across`",
    );
    bank("\"- legs -\"", "\"- - -\"", "places", "not placed: legs");
    bank("\"- legs -\"", "\"- legs head\"", "places", "placed twice");
    bank("\"- legs -\"", "\"- legs\"", "places", "as many places");
    bank("\"- legs -\"", "\"- lgs -\"", "places", "no slot `lgs`");
}

#[test]
fn placed_slots_have_styles_for_what_is_written_on_them() {
    bank(
        "style = \"gear_slot\"",
        "style = \"slot\"",
        "style",
        "also need the style `slot_name`",
    );
    let plain = BANK.replace("style = \"gear_slot\"\n", "");
    assert_ne!(plain, BANK);
    let files = [
        ("ui/bank.toml", &*plain),
        ("ui/inventory.toml", INVENTORY),
        ("ui/base.toml", BASE_THEME),
    ];
    let ui = load(&files).expect("reads");
    assert_eq!(ui.windows["bank"].nodes["gear"].style, "gear_slot");
}

#[test]
fn intents_stay_where_they_make_sense() {
    bank(
        "drag = \"bank_move\"",
        "drag = \"move_item\"",
        "drag",
        "dragging in `bank.slots`",
    );
    bank(
        "intent = \"withdraw\"",
        "intent = \"drop\"",
        "Withdraw",
        "menu of `bank.slots`",
    );
    bank(
        "intent = \"withdraw\", ",
        "",
        "Withdraw",
        "either `intent` or `do`",
    );
    bank("verb = \"Withdraw\", ", "", "withdraw", "needs a `verb`");
    bank(
        "amounts = \"picks\" },\n",
        "amounts = \"search\" },\n",
        "Withdraw",
        "no amount `search`",
    );
    bank(
        "search = \"search\"",
        "search = \"picks\"",
        "search = \"picks\"",
        "no field `picks`",
    );
    bank(
        "first_when_shown = \"gear\"",
        "first_when_shown = \"stored\"",
        "bank_equip",
        "no page `stored`",
    );
    inventory(
        "verb = \"{action}\"",
        "verb = \"Wear\"",
        "item_action",
        "holds `{action}`",
    );
    inventory(
        "verb = \"Drop\"",
        "verb = \"{action}\"",
        "drop",
        "only for `item_action`",
    );
    inventory(
        "intent = \"drop\"",
        "intent = \"drop\", amounts = \"bag\"",
        "drop",
        "takes no amount",
    );
    inventory(
        "{ do = \"use\" }",
        "{ do = \"close\" }",
        "close",
        "menu of `inventory.slots`",
    );
}

#[test]
fn windows_and_looks_are_checked_together() {
    bank(
        "\"inventory\", \"equipment\"",
        "\"inventroy\", \"equipment\"",
        "suspends",
        "did you mean inventory?",
    );
    bank(
        "style = \"title\"",
        "style = \"titel\"",
        "heading",
        "did you mean title?",
    );
    bank(
        "gap = \"pad\"",
        "gap = \"pda\"",
        "body",
        "space in theme `base` called `pda`",
    );
    let twice = format!("{BASE_THEME}{INVENTORY}");
    let errors = load(&[("ui/a.toml", INVENTORY), ("ui/b.toml", &twice)]).unwrap_err();
    assert!(errors[0].message.contains("already defined in ui/a.toml"));
    let errors = load(&[("ui/inventory.toml", INVENTORY)]).unwrap_err();
    assert!(errors[0].message.contains("[theme.base]"));
}

#[test]
fn a_theme_says_what_is_wrong_with_it() {
    base(
        "life = \"#c83a2a\"\n",
        "",
        "theme.base",
        "no color for life",
    );
    base("life = \"#c83a2a\"", "life = \"red\"", "life", "`#rrggbb`");
    base(
        "life = \"#c83a2a\"",
        "life = \"#+83a2a\"",
        "life",
        "`#rrggbb`",
    );
    base("pad = 14", "pad = -1", "pad", "expected points");
    base(
        "notice = { kind = \"fill\", color = \"#1d1a178c\", radius = 4 }",
        "notice = { kind = \"fill\", radius = 4 }",
        "notice",
        "a `color`, an `edge`",
    );
    base(
        "side = \"top\", size = 1",
        "side = \"top\"",
        "rule",
        "`size` is missing",
    );
    base(
        "corner = 10",
        "corner = 10, dash = 1",
        "corner = 10",
        "not a key of the layer `image`",
    );
    base(
        "shade_lock = { color = \"dim\" }",
        "shade_lock = { color = \"dmi\" }",
        "shade_lock",
        "did you mean dim?",
    );
    base(
        "edit_outline = { frame = \"amber_edge\" }",
        "edit_outline = { frame = \"amber_egde\" }",
        "edit_outline",
        "did you mean amber_edge?",
    );
    base(
        "size = 12, tracking = 1.5",
        "size = 12, tracking = nan",
        "window_title",
        "expected points",
    );
    base(
        "padding = 9",
        "padding = [9, 9, 9]",
        "padded",
        "two of them as [x, y]",
    );
}

#[test]
fn every_problem_is_told_at_once() {
    let errors = broken("ui/bank.toml", "cell = 48", "cell = 0\nwat = 1");
    assert!(errors.len() >= 2, "{errors:#?}");
}

#[test]
fn a_state_is_the_plain_form_with_its_own_changes() {
    let ui = shipped();
    let styles = &ui.themes[BASE].styles;
    let button = &styles["button"];
    let held = button.look(State::HoverPressed);
    assert_eq!(held, button.look(State::Pressed));
    assert_eq!(held.frame.as_deref(), Some("button_pressed"));
    assert_eq!(held.padding, button.plain.padding);
    // A focus frame is drawn over the plain one, so one that says nothing adds nothing.
    assert_eq!(button.look(State::Focus).frame, None);
    let field = styles["field"].look(State::Focus);
    assert_eq!(field.frame.as_deref(), Some("amber_edge"));
    assert_eq!(field.color, styles["field"].plain.color);
}
