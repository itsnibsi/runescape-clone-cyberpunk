//! The shipped files read, and every rule of the format is refused by name and line when broken.

use super::*;
use crate::content::{ContainerDef, ContentError, load_defs};
use crate::protocol::ClientMessage;
use std::path::Path;

const BANK: &str = include_str!("../../../content/ui/bank.toml");
const SKILLS: &str = include_str!("../../../content/ui/skills.toml");
const CHARACTER: &str = include_str!("../../../content/ui/character.toml");
const COMBAT: &str = include_str!("../../../content/ui/combat.toml");
const JOURNAL: &str = include_str!("../../../content/ui/journal.toml");
const ABILITIES: &str = include_str!("../../../content/ui/abilities.toml");
const MESSAGES: &str = include_str!("../../../content/ui/messages.toml");
const INVENTORY: &str = include_str!("../../../content/ui/inventory.toml");
const EQUIPMENT: &str = include_str!("../../../content/ui/equipment.toml");
const SHOP: &str = include_str!("../../../content/ui/shop.toml");
const TRADE: &str = include_str!("../../../content/ui/trade.toml");
const EXCHANGE: &str = include_str!("../../../content/ui/exchange.toml");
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
        ("ui/equipment.toml", EQUIPMENT),
        ("ui/inventory.toml", INVENTORY),
        ("ui/shop.toml", SHOP),
        ("ui/messages.toml", MESSAGES),
        ("ui/abilities.toml", ABILITIES),
        ("ui/journal.toml", JOURNAL),
        ("ui/character.toml", CHARACTER),
        ("ui/combat.toml", COMBAT),
        ("ui/skills.toml", SKILLS),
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
        "ui/shop.toml" => SHOP,
        "ui/character.toml" => CHARACTER,
        "ui/combat.toml" => COMBAT,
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

fn shop(old: &str, new: &str, on: &str, says: &str) {
    refused("ui/shop.toml", old, new, on, says);
}

#[test]
fn a_widget_shows_only_what_it_can() {
    for (old, new, says) in [
        (
            "bind = \"shop.name\"",
            "bind = \"shop.money\"",
            "`shop.money` is not words",
        ),
        (
            "bind = \"shop.total\"",
            "bind = \"shop.name\"",
            "`shop.name` is not an amount of Scrip",
        ),
        (
            "bind = \"shop.slots\"",
            "bind = \"shop.name\"",
            "`shop.name` is not items",
        ),
    ] {
        shop(old, new, new, says);
    }
    shop(
        ", bind = \"shop.money\"",
        "",
        "money =",
        "`bind` is missing",
    );
    shop(
        "rule = { type = \"separator\" }",
        "rule = { type = \"separator\", text = \"x\" }",
        "rule =",
        "`text` is not a key of `separator`",
    );
    shop(
        "gap = \"gap\"\ntitle_width",
        "gap = \"wide\"\ntitle_width",
        "gap = \"wide\"",
        "wide",
    );
}

#[test]
fn a_shop_offers_amounts_in_order_and_only_what_it_buys() {
    let ui = shipped();
    let words = |node: &str, sellable: bool| -> Vec<String> {
        let asked = Asked {
            slot: 3,
            item: 7,
            actions: &[],
            wearable: false,
            sellable,
            amounts: &[],
            shown: &[],
        };
        let offers = resolve_menu(&ui.windows["shop"], node, &asked);
        offers.into_iter().map(|offer| offer.verb).collect()
    };
    let shelf = ["Buy 1", "Buy 5", "Buy 10", "Buy All", "Buy X…", "", ""];
    assert_eq!(words("shelf", false), shelf);
    assert_eq!(words("carried", true)[3], "Sell All");
    assert_eq!(words("carried", false), ["", ""]);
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
    let mut seen: Vec<&str> = [
        "bank",
        "combat",
        "shop",
        "equipment",
        "skills",
        "character",
        "journal",
    ]
    .iter()
    .flat_map(|window| ui.windows[*window].nodes.values())
    .map(|n| match n.widget {
        Widget::Row { .. } => "row",
        Widget::Column { .. } => "column",
        Widget::Panel { .. } => "panel",
        Widget::Scroll { .. } => "scroll",
        Widget::Tabs { .. } => "tabs",
        Widget::Label { .. } => "label",
        Widget::Button { .. } => "button",
        Widget::Field { .. } => "field",
        Widget::Amount { .. } => "amount",
        Widget::Slots(_) => "slots",
        Widget::List { .. } => "list",
        Widget::Picture(_) => "picture",
        Widget::Line { .. } => "line",
        Widget::Choice { show, .. } => match show {
            Choosing::Buttons { .. } => "choice",
            Choosing::Dropdown => "dropdown",
            Choosing::Cycle => "cycle",
        },
        Widget::Separator => "separator",
        Widget::Price { .. } => "price",
        Widget::Quantity { .. } => "quantity",
    })
    .collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 19, "{seen:?}");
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
        ("ui/c.toml", SHOP),
        ("ui/b.toml", INVENTORY),
        ("ui/d.toml", EQUIPMENT),
        ("ui/e.toml", SKILLS),
        ("ui/f.toml", CHARACTER),
        ("ui/l.toml", COMBAT),
        ("ui/g.toml", JOURNAL),
        ("ui/h.toml", ABILITIES),
        ("ui/i.toml", MESSAGES),
        ("ui/j.toml", TRADE),
        ("ui/k.toml", EXCHANGE),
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
    let errors = broken("ui/bank.toml", "style = \"gear_slot\"", "style = \"slot\"");
    for (error, part) in errors.iter().zip(["slot_name", "slot_filled"]) {
        let says = format!("also needs the style `{part}`");
        assert!(error.message.contains(&says), "{errors:#?}");
    }
    assert_eq!(errors.len(), 2);
    let plain = BANK.replace("style = \"gear_slot\"\n", "");
    assert_ne!(plain, BANK);
    let files = [
        ("ui/bank.toml", &*plain),
        ("ui/inventory.toml", INVENTORY),
        ("ui/equipment.toml", EQUIPMENT),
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
fn a_choice_has_as_many_titles_as_the_game_has() {
    let short = "titles = [\"Accurate\", \"Aggressive\", \"Defensive\"]";
    refused(
        "ui/combat.toml",
        "titles = [\"Accurate\", \"Aggressive\", \"Defensive\", \"Controlled\"]",
        short,
        "titles",
        "a choice of 4",
    );
    refused(
        "ui/combat.toml",
        "bind = \"combat.style\"",
        "bind = \"character.level\"",
        "bind",
        "is not a choice",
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

/// What the bank offers for slot 3: each line's words, and what it sends.
fn offered(node: &str, actions: &[&str], wearable: bool, page: &str) -> Vec<(String, String)> {
    let ui = shipped();
    let actions: Vec<String> = actions.iter().map(ToString::to_string).collect();
    let asked = Asked {
        slot: 3,
        item: 7,
        actions: &actions,
        wearable,
        sellable: true,
        amounts: &[("picks".to_string(), 5)],
        shown: &[page.to_string()],
    };
    resolve_menu(&ui.windows["bank"], node, &asked)
        .into_iter()
        .map(|offer| {
            let does = match offer.does {
                Does::Client(action) => action.name().to_string(),
                Does::Send {
                    typed_in: Some(node),
                    ..
                } => format!("type in {node}"),
                Does::Send { intent, args, .. } => {
                    format!("{:?}", intent.message(&args).expect("everything it needs"))
                }
            };
            (offer.verb, does)
        })
        .collect()
}

fn words(offers: &[(String, String)]) -> Vec<&str> {
    offers.iter().map(|(verb, _)| verb.as_str()).collect()
}

#[test]
fn a_menu_leads_with_the_picked_amount() {
    let menu = offered("stored", &[], false, "carried");
    assert_eq!(
        words(&menu),
        [
            "Withdraw 5",
            "Withdraw 1",
            "Withdraw 10",
            "Withdraw All",
            "Withdraw X…",
            "",
            ""
        ]
    );
    assert_eq!(menu[0].1, "Withdraw { slot: 3, item: 7, amount: 5 }");
    assert_eq!(
        menu[3].1,
        "Withdraw { slot: 3, item: 7, amount: 4294967295 }"
    );
    assert_eq!(menu[4].1, "type in picks");
    assert_eq!([&*menu[5].1, &*menu[6].1], ["examine", "cancel"]);
    let carried = offered("carried", &["Wear"], true, "carried");
    assert_eq!(carried[0].1, "Deposit { slot: 3, amount: 5 }");
}

#[test]
fn banked_gear_goes_on_first_only_while_the_gear_shows() {
    let gear = offered("stored", &["Wear"], true, "gear");
    assert_eq!(gear[0].0, "Wear");
    assert_eq!(gear[0].1, "BankEquip { slot: 3, item: 7 }");
    assert_eq!(gear[1].0, "Withdraw 5");
    let bag = offered("stored", &["Wear"], true, "carried");
    assert_eq!(words(&bag)[4..6], ["Withdraw X…", "Wear"]);
    // Food has an action, but the bank only puts things on.
    let food = offered("stored", &["Eat"], false, "gear");
    assert_eq!(food[0].0, "Withdraw 5");
    assert!(!words(&food).contains(&"Eat"));
}

#[test]
fn a_carried_item_offers_each_of_its_actions() {
    let ui = shipped();
    let actions = ["Eat", "Charge", "Wear"].map(String::from);
    let asked = Asked {
        slot: 2,
        item: 7,
        actions: &actions,
        wearable: true,
        sellable: true,
        amounts: &[],
        shown: &[],
    };
    let sent: Vec<String> = resolve_menu(&ui.windows["inventory"], "bag", &asked)
        .into_iter()
        .map(|offer| match offer.does {
            Does::Send { intent, args, .. } => {
                format!("{} {:?}", offer.verb, intent.message(&args).expect("sent"))
            }
            Does::Client(action) => action.name().to_string(),
        })
        .collect();
    assert_eq!(
        sent,
        [
            "Eat Eat { slot: 2 }",
            "Charge UseCell { slot: 2 }",
            "Wear Equip { slot: 2 }",
            "use",
            "Drop DropItem { slot: 2 }",
            "examine",
            "cancel"
        ]
    );
}

#[test]
fn an_intent_without_what_it_needs_sends_nothing() {
    let none = Args::default();
    for name in [
        "move_item",
        "bank_move",
        "item_action",
        "drop",
        "withdraw",
        "bank_equip",
        "deposit",
        "deposit_worn",
        "deposit_all",
    ] {
        let intent = Intent::named(name).expect(name);
        assert_eq!(intent.name(), name);
        assert_eq!(intent.message(&none), None, "{name}");
    }
    assert!(Intent::BankClose.message(&none).is_some());
    assert_eq!(Intent::named("nothing"), None);
}

#[test]
fn an_intent_that_moves_amounts_needs_a_place_to_pick_one() {
    bank(
        "intent = \"deposit\", amounts = \"picks\"",
        "intent = \"deposit\"",
        "menu",
        "needs `amounts`",
    );
}

#[test]
fn each_intent_sends_its_own_message() {
    let args = Args {
        slot: Some(1),
        item: Some(2),
        amount: Some(3),
        from: Some(4),
        to: Some(5),
        worn: Some(true),
        action: Some("Eat".to_string()),
    };
    let sent = |name| Intent::named(name).and_then(|i| i.message(&args));
    use ClientMessage as M;
    for (name, message) in [
        ("move_item", M::MoveItem { from: 4, to: 5 }),
        (
            "bank_move",
            M::BankMove {
                from: 4,
                to: 5,
                item: 2,
            },
        ),
        ("item_action", M::Eat { slot: 1 }),
        ("drop", M::DropItem { slot: 1 }),
        (
            "withdraw",
            M::Withdraw {
                slot: 1,
                item: 2,
                amount: 3,
            },
        ),
        ("bank_equip", M::BankEquip { slot: 1, item: 2 }),
        ("deposit", M::Deposit { slot: 1, amount: 3 }),
        ("deposit_worn", M::DepositWorn { slot: 1 }),
        ("deposit_all", M::DepositAll { worn: true }),
        ("bank_close", M::BankClose),
        (
            "buy",
            M::Buy {
                slot: 1,
                item: 2,
                amount: 3,
            },
        ),
        (
            "sell",
            M::Sell {
                slot: 1,
                item: 2,
                amount: 3,
            },
        ),
        ("shop_close", M::ShopClose),
        (
            "trade_offer",
            M::TradeOffer {
                slot: 1,
                item: 2,
                amount: 3,
            },
        ),
        (
            "trade_withdraw",
            M::TradeWithdraw {
                slot: 1,
                item: 2,
                amount: 3,
            },
        ),
        ("trade_decline", M::TradeDecline),
        ("exchange_close", M::ExchangeClose),
    ] {
        assert_eq!(sent(name), Some(message), "{name}");
    }
}
