//! Windows: what each widget may say, and that the names in a window lead somewhere.

use super::load::{Problem, Report, unknown_key};
use super::raw::{RawAcross, RawChoice, RawEntry, RawNode, RawSize, RawType, RawWindow, SizeRule};
use super::{
    Action, Align, Condition, Data, Event, Extra, Icon, Intent, Length, Picture, Placement, Role,
    Sort, Ui,
};
use super::{BASE, Theme};
use crate::content::ContainerDef;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub place: Place,
    /// The top node.
    pub root: String,
    pub nodes: BTreeMap<String, Node>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The player opens, moves and sizes it.
    Dock {
        title: String,
        icon: Icon,
        min: [u32; 2],
        max: Option<[u32; 2]>,
        /// `[x, y, width, height]`.
        home: [u32; 4],
    },
    /// Over the middle of the screen, when the server opens it.
    Center {
        opens: Event,
        on_close: Intent,
        suspends: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub width: Size,
    pub height: Size,
    /// The style it is drawn in: the one it names, else the one named after its type.
    pub style: String,
    /// What pointing at it says, or nothing.
    pub tip: String,
    pub widget: Widget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Fit,
    Fill,
    Points(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Widget {
    Row {
        children: Vec<String>,
        gap: Length,
    },
    Column {
        children: Vec<String>,
        gap: Length,
    },
    Panel {
        children: Vec<String>,
        gap: Length,
    },
    /// A column that scrolls when it is higher than its room.
    Scroll {
        children: Vec<String>,
        gap: Length,
    },
    /// Each page with the title on its button.
    Tabs {
        pages: Vec<(String, String)>,
        /// Where the buttons stand.
        align: Align,
        /// Between the buttons and the page.
        gap: Length,
        /// The least width of a button.
        title_width: u32,
    },
    Label {
        /// What it says until the game has told it more, if it is told at all.
        text: String,
        bind: Option<Data>,
        align: Align,
        hides: bool,
        whole: bool,
    },
    /// Rows that the game makes, in its style.
    List {
        bind: Data,
        across: u32,
        gap: Length,
    },
    Picture(Picture),
    /// Words on the left, and on the right what the game says of them.
    Line {
        text: String,
        bind: Data,
        wraps: bool,
    },
    /// One of a few, as `show` lays them out.
    Choice {
        show: Choosing,
        bind: Data,
        titles: Vec<String>,
        /// As many as there are titles, or none.
        tips: Vec<String>,
        gap: Length,
    },
    /// A line across.
    Separator,
    /// An amount of Scrip.
    Price {
        text: String,
        unit: String,
        bind: Data,
        hides: bool,
    },
    /// How many, from 1 to the most there can be.
    Quantity {
        /// The words on the button for the most.
        text: String,
        /// What a menu offers.
        choices: Vec<Choice>,
    },
    Button {
        text: Option<String>,
        icon: Option<Icon>,
        press: Press,
    },
    Field {
        hint: String,
        clear: bool,
    },
    Amount {
        text: String,
        choices: Vec<Choice>,
    },
    Slots(Slots),
}

/// How a choice is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choosing {
    /// A button for each, of which one is down.
    Buttons { across: u32 },
    /// The one in force, with the rest in a list under it.
    Dropdown,
    /// The one in force; a press goes on to the next.
    Cycle,
}

/// What a button or a menu entry does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    Intent {
        intent: Intent,
        /// `deposit_all`: the page that makes it bank what is worn.
        worn_when_shown: Option<String>,
    },
    Do(Action),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Count(u32),
    All,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slots {
    pub bind: Data,
    pub cell: u32,
    pub across: Across,
    pub flush: bool,
    pub drag: Option<Intent>,
    pub menu: Vec<Entry>,
    pub search: Option<String>,
    pub tooltip_extras: Vec<Extra>,
}

impl Slots {
    /// Whether a picture places them by name.
    pub fn is_placed(&self) -> bool {
        matches!(self.across, Across::Places(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Across {
    /// As many as fit the width.
    Auto,
    Fixed {
        across: u32,
        rows: u32,
    },
    /// Rows of places in the container, `None` for a gap.
    Places(Vec<Vec<Option<usize>>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Empty for what the client does: it has its own words.
    pub verb: String,
    pub press: Press,
    pub amounts: Option<String>,
    pub when: Option<Condition>,
    pub first_when_shown: Option<String>,
}

/// What a button can do, and a menu cannot.
const BUTTONS_DO: &[Action] = &[
    Action::Close,
    Action::Trade,
    Action::Back,
    Action::Send,
    Action::Accept,
    Action::More,
];

const COMMON: &[&str] = &["type", "width", "height", "style", "tip"];
pub(super) const DOCK: &[&str] = &["title", "icon", "min", "max", "home"];
pub(super) const CENTER: &[&str] = &["opens", "on_close", "suspends"];

impl RawType {
    pub(super) const ALL: [RawType; 19] = [
        RawType::Row,
        RawType::Column,
        RawType::Panel,
        RawType::Scroll,
        RawType::Tabs,
        RawType::Label,
        RawType::Button,
        RawType::Field,
        RawType::Amount,
        RawType::Slots,
        RawType::List,
        RawType::Picture,
        RawType::Line,
        RawType::Choice,
        RawType::Dropdown,
        RawType::Cycle,
        RawType::Separator,
        RawType::Price,
        RawType::Quantity,
    ];

    pub(super) fn named(name: &str) -> Option<RawType> {
        RawType::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            RawType::Row => "row",
            RawType::Column => "column",
            RawType::Panel => "panel",
            RawType::Scroll => "scroll",
            RawType::Tabs => "tabs",
            RawType::Label => "label",
            RawType::Button => "button",
            RawType::Field => "field",
            RawType::Amount => "amount",
            RawType::Slots => "slots",
            RawType::List => "list",
            RawType::Picture => "picture",
            RawType::Line => "line",
            RawType::Choice => "choice",
            RawType::Dropdown => "dropdown",
            RawType::Cycle => "cycle",
            RawType::Separator => "separator",
            RawType::Price => "price",
            RawType::Quantity => "quantity",
        }
    }

    /// Its own keys, beside the common ones.
    fn keys(self) -> &'static [&'static str] {
        match self {
            RawType::Row | RawType::Column | RawType::Panel | RawType::Scroll => {
                &["children", "gap"]
            }
            RawType::Tabs => &["pages", "titles", "align", "gap", "title_width"],
            RawType::Label => &["text", "bind", "align", "hides", "whole"],
            RawType::List => &["bind", "across", "gap"],
            RawType::Picture => &["picture"],
            RawType::Line => &["text", "bind", "wraps"],
            RawType::Choice => &["bind", "titles", "tips", "across", "gap"],
            RawType::Dropdown => &["bind", "titles"],
            RawType::Cycle => &["bind", "titles", "tips"],
            RawType::Separator => &[],
            RawType::Price => &["text", "unit", "bind", "hides"],
            RawType::Button => &["text", "icon", "intent", "do", "worn_when_shown"],
            RawType::Field => &["text", "clear"],
            RawType::Amount | RawType::Quantity => &["text", "choices"],
            RawType::Slots => &[
                "bind",
                "cell",
                "across",
                "places",
                "rows",
                "flush",
                "drag",
                "menu",
                "search",
                "tooltip_extras",
            ],
        }
    }

    /// Every key it may have but `type`, and whether it must have it by itself.
    pub(super) fn all_keys(self) -> Vec<(&'static str, bool)> {
        let must: &[&str] = match self {
            RawType::Row | RawType::Column | RawType::Panel | RawType::Scroll => &["children"],
            RawType::Tabs => &["pages", "titles"],
            RawType::Label => &["text"],
            RawType::Button | RawType::Field | RawType::Separator => &[],
            RawType::Price | RawType::List => &["bind"],
            RawType::Line => &["text", "bind"],
            RawType::Choice | RawType::Dropdown | RawType::Cycle => &["bind", "titles"],
            RawType::Picture => &["picture"],
            RawType::Amount | RawType::Quantity => &["text", "choices"],
            RawType::Slots => &["bind", "cell"],
        };
        self.known()
            .into_iter()
            .filter(|key| *key != "type")
            .map(|key| (key, must.contains(&key)))
            .collect()
    }

    fn known(self) -> Vec<&'static str> {
        let mut known = [COMMON, self.keys()].concat();
        // Nothing would be drawn of it.
        known.retain(|key| *key != "style" || self.style() != "plain");
        known
    }

    /// The style of one that names none.
    pub(super) fn style(self) -> &'static str {
        match self {
            // Only their children are drawn.
            RawType::Row | RawType::Column | RawType::Tabs => "plain",
            RawType::Scroll => "padded",
            RawType::List => "card",
            RawType::Choice | RawType::Dropdown | RawType::Cycle => "button",
            RawType::Amount | RawType::Picture => "label",
            RawType::Slots => "slot",
            RawType::Quantity => "field",
            drawn => drawn.name(),
        }
    }
}

pub(super) fn read(
    mut table: toml::Table,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<Window> {
    let before = report.found.len();
    let nodes = read_nodes(table.remove("node"), containers, report);
    for key in table.keys() {
        let known = [&["place", "root", "node"], DOCK, CENTER].concat();
        if !known.contains(&key.as_str()) {
            unknown_key(report, key, &known, "a window");
        }
    }
    table.retain(|key, _| {
        ["place", "root"].contains(&key) || DOCK.contains(&key) || CENTER.contains(&key)
    });
    let keys: Vec<String> = table.keys().cloned().collect();
    let raw: RawWindow = report.read(table)?;
    let place = read_place(&raw, &keys, report);
    let root = report.need(raw.root, "root");
    // Whether the names lead somewhere can only be told of nodes that were read.
    if report.found.len() > before {
        return None;
    }
    let window = Window {
        place: place?,
        root: root?,
        nodes: nodes?,
    };
    check_tree(&window, report);
    check_names(&window, report);
    (report.found.len() == before).then_some(window)
}

fn read_place(raw: &RawWindow, keys: &[String], report: &mut Report<'_>) -> Option<Place> {
    let place = report.need(raw.place, "place")?;
    let (forbidden, owner) = match place {
        Placement::Dock => (CENTER, "a dock window"),
        Placement::Center => (DOCK, "a centered window"),
    };
    for key in keys.iter().filter(|k| forbidden.contains(&k.as_str())) {
        report
            .at(key)
            .wrong(format!("`{key}` is not a key of {owner}"));
    }
    if place == Placement::Center {
        let opens = report.need(raw.opens, "opens");
        let on_close = report.need(raw.on_close, "on_close");
        if on_close.is_some_and(|intent| intent.role() != Role::OnClose) {
            report
                .at("on_close")
                .wrong("this intent cannot be sent by closing a window");
        }
        return Some(Place::Center {
            opens: opens?,
            on_close: on_close?,
            suspends: raw.suspends.clone().unwrap_or_default(),
        });
    }
    let title = report.need(raw.title.clone(), "title");
    if title.as_ref().is_some_and(|t| t.trim().is_empty()) {
        report.at("title").wrong("`title` is empty");
    }
    let icon = report.need(raw.icon, "icon");
    let min = report.need(raw.min, "min");
    let home = report.need(raw.home, "home");
    if let (Some(min), Some(home)) = (min, home) {
        if home[2] < min[0] || home[3] < min[1] {
            report.at("home").wrong("it starts smaller than `min`");
        }
        if let Some(max) = raw.max {
            if max[0] < min[0] || max[1] < min[1] {
                report.at("max").wrong("`max` is smaller than `min`");
            } else if home[2] > max[0] || home[3] > max[1] {
                report.at("home").wrong("it starts bigger than `max`");
            }
        }
    }
    Some(Place::Dock {
        title: title?,
        icon: icon?,
        min: min?,
        max: raw.max,
        home: home?,
    })
}

fn read_nodes(
    value: Option<toml::Value>,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<BTreeMap<String, Node>> {
    let value = report.need(value, "node")?;
    let mut report = report.at("node");
    let mut nodes = BTreeMap::new();
    for (name, value) in report.table(value)? {
        let mut report = report.at(&name);
        if !report.name(&name) {
            continue;
        }
        let Some(table) = report.table(value) else {
            continue;
        };
        if let Some(node) = read_node(table, containers, &mut report) {
            nodes.insert(name, node);
        }
    }
    Some(nodes)
}

fn read_node(
    mut table: toml::Table,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<Node> {
    let kind = report.need(table.remove("type"), "type")?;
    let kind: RawNode = report.read(toml::Table::from_iter([("type".to_string(), kind)]))?;
    let kind = kind.r#type?;
    let known = kind.known();
    let owner = format!("`{}`", kind.name());
    let mut good = true;
    for key in table.keys().filter(|k| !known.contains(&k.as_str())) {
        unknown_key(report, key, &known, &owner);
        good = false;
    }
    table.retain(|key, _| known.contains(&key));
    let raw: RawNode = report.read(table)?;
    let sizes = [("width", raw.width), ("height", raw.height)].map(|(key, size)| match size {
        None | Some(RawSize::Rule(SizeRule::Fit)) => Size::Fit,
        Some(RawSize::Rule(SizeRule::Fill)) => Size::Fill,
        Some(RawSize::Points(points)) => {
            if points == 0 {
                report.at(key).wrong("a size of 0 shows nothing");
            }
            Size::Points(points)
        }
    });
    let style = raw.style.clone();
    let tip = raw.tip.clone().unwrap_or_default();
    let widget = read_widget(kind, raw, containers, report)?;
    good.then(|| Node {
        width: sizes[0],
        height: sizes[1],
        style: style.unwrap_or_else(|| match &widget {
            Widget::Slots(slots) if slots.is_placed() => "gear_slot".to_string(),
            _ => kind.style().to_string(),
        }),
        tip,
        widget,
    })
}

fn read_widget(
    kind: RawType,
    raw: RawNode,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<Widget> {
    let gap = raw.gap.clone().unwrap_or(Length::Points(0));
    Some(match kind {
        RawType::Row => Widget::Row {
            children: report.need(raw.children, "children")?,
            gap,
        },
        RawType::Column => Widget::Column {
            children: report.need(raw.children, "children")?,
            gap,
        },
        RawType::Panel => Widget::Panel {
            children: report.need(raw.children, "children")?,
            gap,
        },
        RawType::Scroll => Widget::Scroll {
            children: report.need(raw.children, "children")?,
            gap,
        },
        RawType::Tabs => {
            let pages = report.need(raw.pages, "pages");
            let titles = report.need(raw.titles, "titles")?;
            let pages = pages?;
            if pages.is_empty() || pages.len() != titles.len() {
                report
                    .at("titles")
                    .wrong("`pages` and `titles` go together, at least one of each");
                return None;
            }
            Widget::Tabs {
                pages: pages.into_iter().zip(titles).collect(),
                align: raw.align.unwrap_or(Align::Center),
                gap: raw.gap.unwrap_or(Length::Space("tight".to_string())),
                title_width: raw.title_width.unwrap_or(0),
            }
        }
        RawType::Label => Widget::Label {
            text: report.need(raw.text, "text")?,
            bind: match raw.bind {
                Some(bind) => Some(read_bind(bind, Sort::Words, report)?),
                None => None,
            },
            align: raw.align.unwrap_or(Align::Start),
            hides: raw.hides.unwrap_or(false),
            whole: raw.whole.unwrap_or(false),
        },
        RawType::List => {
            let bind = report.need(raw.bind, "bind")?;
            Widget::List {
                bind: read_bind(bind, Sort::List, report)?,
                across: read_across(raw.across, report)?,
                gap,
            }
        }
        RawType::Line => {
            let text = report.need(raw.text, "text");
            let bind = report.need(raw.bind, "bind")?;
            Widget::Line {
                bind: read_bind(bind, Sort::Words, report)?,
                text: text?,
                wraps: raw.wraps.unwrap_or(false),
            }
        }
        RawType::Choice | RawType::Dropdown | RawType::Cycle => {
            let titles = report.need(raw.titles, "titles");
            let bind = report.need(raw.bind, "bind")?;
            let bind = read_bind(bind, Sort::Choice, report)?;
            let titles = titles?;
            let tips = raw.tips.unwrap_or_default();
            for (key, many) in [("titles", titles.len()), ("tips", tips.len())] {
                if many != bind.choices() && (key == "titles" || many > 0) {
                    report.at(key).wrong(format!(
                        "`{}` is a choice of {}",
                        bind.name(),
                        bind.choices()
                    ));
                    return None;
                }
            }
            Widget::Choice {
                show: match kind {
                    RawType::Dropdown => Choosing::Dropdown,
                    RawType::Cycle => Choosing::Cycle,
                    _ => Choosing::Buttons {
                        across: read_across(raw.across, report)?,
                    },
                },
                bind,
                titles,
                tips,
                gap,
            }
        }
        RawType::Picture => Widget::Picture(report.need(raw.picture, "picture")?),
        RawType::Separator => Widget::Separator,
        RawType::Price => {
            let bind = report.need(raw.bind, "bind")?;
            Widget::Price {
                text: raw.text.unwrap_or_default(),
                unit: raw.unit.unwrap_or_default(),
                bind: read_bind(bind, Sort::Price, report)?,
                hides: raw.hides.unwrap_or(false),
            }
        }
        RawType::Button => read_button(raw, report)?,
        RawType::Field => Widget::Field {
            hint: raw.text.unwrap_or_default(),
            clear: raw.clear.unwrap_or(false),
        },
        RawType::Amount => {
            let (text, choices) = read_amount(raw, report)?;
            Widget::Amount { text, choices }
        }
        RawType::Quantity => {
            let (text, choices) = read_amount(raw, report)?;
            Widget::Quantity { text, choices }
        }
        RawType::Slots => Widget::Slots(read_slots(raw, containers, report)?),
    })
}

/// How many side by side, 1 unless it says so.
fn read_across(across: Option<RawAcross>, report: &mut Report<'_>) -> Option<u32> {
    match across {
        None => Some(1),
        Some(RawAcross::Slots(across)) if across > 0 => Some(across),
        _ => {
            report
                .at("across")
                .wrong("`across` is a number here, at least 1");
            None
        }
    }
}

/// A data name that stands for what this widget can show.
fn read_bind(bind: Data, wanted: Sort, report: &mut Report<'_>) -> Option<Data> {
    if bind.sort() == wanted {
        return Some(bind);
    }
    let what = match wanted {
        Sort::Items => "items",
        Sort::Words => "words",
        Sort::Price => "an amount of Scrip",
        Sort::List => "a list",
        Sort::Choice => "a choice",
    };
    report
        .at("bind")
        .wrong(format!("`{}` is not {what}", bind.name()));
    None
}

fn read_amount(raw: RawNode, report: &mut Report<'_>) -> Option<(String, Vec<Choice>)> {
    let text = report.need(raw.text, "text");
    let choices = report.need(raw.choices, "choices")?;
    if choices.is_empty() || choices.iter().any(|c| matches!(c, RawChoice::Count(0))) {
        report
            .at("choices")
            .wrong("give at least one amount, and none of 0");
        return None;
    }
    let choices: Vec<Choice> = choices
        .into_iter()
        .map(|choice| match choice {
            RawChoice::Count(n) => Choice::Count(n),
            RawChoice::All(_) => Choice::All,
        })
        .collect();
    if (1..choices.len()).any(|i| choices[..i].contains(&choices[i])) {
        report.at("choices").wrong("the same amount is there twice");
        return None;
    }
    Some((text?, choices))
}

fn read_button(raw: RawNode, report: &mut Report<'_>) -> Option<Widget> {
    if raw.text.is_some() == raw.icon.is_some() {
        report.wrong("a button has either `text` or `icon`");
        return None;
    }
    let worn_when_shown = raw.worn_when_shown;
    let press = match (raw.intent, raw.r#do) {
        (Some(intent), None) => {
            if intent.role() != Role::Button {
                report
                    .at("intent")
                    .wrong("this intent cannot be sent by a button");
                return None;
            }
            if intent == Intent::DepositAll {
                report.need(worn_when_shown.as_ref(), "worn_when_shown")?;
            }
            Press::Intent {
                intent,
                worn_when_shown,
            }
        }
        (None, Some(action)) => {
            if !BUTTONS_DO.contains(&action) {
                report.at("do").wrong(
                    "a button can only do `close`, `trade`, `back`, `send`, `accept` or `more`",
                );
                return None;
            }
            if worn_when_shown.is_some() {
                report
                    .at("worn_when_shown")
                    .wrong("only for the intent `deposit_all`");
                return None;
            }
            Press::Do(action)
        }
        _ => {
            report.wrong("a button has either `intent` or `do`");
            return None;
        }
    };
    Some(Widget::Button {
        text: raw.text,
        icon: raw.icon,
        press,
    })
}

fn read_slots(
    raw: RawNode,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<Slots> {
    let before = report.found.len();
    let cell = report.need(raw.cell, "cell");
    if cell == Some(0) {
        report.at("cell").wrong("a slot of 0 points shows nothing");
    }
    let bind = report.need(raw.bind, "bind")?;
    let bind = read_bind(bind, Sort::Items, report)?;
    let across = match (raw.across, &raw.places) {
        (Some(RawAcross::Slots(across)), None) => {
            if across == 0 || raw.rows == Some(0) {
                report.wrong("`across` and `rows` are at least 1");
            }
            let rows = report.need(raw.rows, "rows").unwrap_or(1);
            Some(Across::Fixed { across, rows })
        }
        (Some(RawAcross::Auto(_)), None) => {
            if raw.rows.is_some() {
                report
                    .at("rows")
                    .wrong("`rows` goes with a number `across`");
            }
            Some(Across::Auto)
        }
        (None, Some(places)) => {
            for (key, there) in [
                ("rows", raw.rows.is_some()),
                ("flush", raw.flush.is_some()),
                ("drag", raw.drag.is_some()),
                ("search", raw.search.is_some()),
            ] {
                if there {
                    report
                        .at(key)
                        .wrong(format!("`{key}` does not go with `places`"));
                }
            }
            read_places(places, bind, containers, &mut report.at("places"))
        }
        _ => {
            report.wrong("slots have either `across` or `places`");
            None
        }
    };
    if raw.drag.is_some_and(|drag| drag.role() != Role::Drag(bind)) {
        report.at("drag").wrong(format!(
            "this intent cannot be sent by dragging in `{}`",
            bind.name()
        ));
    }
    let mut menu = Vec::new();
    for (i, entry) in raw.menu.unwrap_or_default().into_iter().enumerate() {
        let mut list = report.at("menu");
        menu.extend(read_entry(entry, bind, &mut list.at(i)));
    }
    if report.found.len() > before {
        return None;
    }
    Some(Slots {
        bind,
        cell: cell?,
        across: across?,
        flush: raw.flush.unwrap_or(false),
        drag: raw.drag,
        menu,
        search: raw.search,
        tooltip_extras: raw.tooltip_extras.unwrap_or_default(),
    })
}

/// Every named slot of the container, each exactly once.
fn read_places(
    rows: &[String],
    bind: Data,
    containers: &BTreeMap<String, ContainerDef>,
    report: &mut Report<'_>,
) -> Option<Across> {
    let container = bind.container().and_then(|name| containers.get(name));
    let Some(container) = container.filter(|c| !c.slots.is_empty()) else {
        report.wrong(format!(
            "the slots of `{}` have no names; use `across`",
            bind.name()
        ));
        return None;
    };
    let before = report.found.len();
    let mut seen = BTreeSet::new();
    let mut places: Vec<Vec<Option<usize>>> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut report = report.at(i);
        let mut line = Vec::new();
        for name in row.split_whitespace() {
            if name == "-" {
                line.push(None);
                continue;
            }
            let slot = container.slot_named(name);
            if slot.is_none() {
                report.missing("slot", name, container.slots.iter().map(String::as_str));
            } else if !seen.insert(name) {
                report.wrong(format!("`{name}` is placed twice"));
            }
            line.push(slot);
        }
        if places
            .first()
            .is_some_and(|first| first.len() != line.len())
        {
            report.wrong("every row has as many places; write `-` for a gap");
        }
        places.push(line);
    }
    let left: Vec<&str> = container
        .slots
        .iter()
        .map(String::as_str)
        .filter(|name| !seen.contains(name))
        .collect();
    if report.found.len() == before && !left.is_empty() {
        report.wrong(format!("not placed: {}", left.join(", ")));
    }
    (report.found.len() == before).then_some(Across::Places(places))
}

fn read_entry(raw: RawEntry, bind: Data, report: &mut Report<'_>) -> Option<Entry> {
    let before = report.found.len();
    let press = match (raw.intent, raw.r#do) {
        (Some(intent), None) => {
            if intent.role() != Role::Menu(bind) {
                report.wrong(format!(
                    "this intent cannot be in the menu of `{}`",
                    bind.name()
                ));
                return None;
            }
            let action = raw.verb.as_ref().is_some_and(|v| v.contains("{action}"));
            if raw.verb.is_none() {
                report.wrong("an entry with `intent` needs a `verb`");
            } else if intent == Intent::ItemAction && !action {
                report.wrong("the verb of `item_action` holds `{action}`, the item's own");
            } else if action && !intent.names_action() {
                report.wrong("`{action}` is only for `item_action` and `bank_equip`");
            }
            if raw.amounts.is_some() && !intent.takes_amount() {
                report.wrong("this intent takes no amount");
            } else if raw.amounts.is_none() && intent.takes_amount() {
                report.wrong("this intent needs `amounts`, the node to pick one in");
            }
            Press::Intent {
                intent,
                worn_when_shown: None,
            }
        }
        (None, Some(action)) => {
            if BUTTONS_DO.contains(&action) || action == Action::Use && bind != Data::InventorySlots
            {
                report.wrong(format!("this cannot be in the menu of `{}`", bind.name()));
            }
            if raw.verb.is_some() || raw.amounts.is_some() {
                report.wrong("`do` has its own words and no amount");
            }
            Press::Do(action)
        }
        _ => {
            report.wrong("a menu entry has either `intent` or `do`");
            return None;
        }
    };
    (report.found.len() == before).then(|| Entry {
        verb: raw.verb.unwrap_or_default(),
        press,
        amounts: raw.amounts,
        when: raw.when,
        first_when_shown: raw.first_when_shown,
    })
}

impl Widget {
    /// The nodes inside it, in order, and the key that names them.
    fn inside(&self) -> (&'static str, Vec<&str>) {
        match self {
            Widget::Row { children, .. }
            | Widget::Column { children, .. }
            | Widget::Panel { children, .. }
            | Widget::Scroll { children, .. } => {
                ("children", children.iter().map(String::as_str).collect())
            }
            Widget::Tabs { pages, .. } => {
                ("pages", pages.iter().map(|(page, _)| &**page).collect())
            }
            _ => ("", Vec::new()),
        }
    }
}

/// Every node hangs under the root, once.
fn check_tree(window: &Window, report: &mut Report<'_>) {
    let known = || window.nodes.keys().map(String::as_str);
    if !window.nodes.contains_key(&window.root) {
        return report.at("root").missing("node", &window.root, known());
    }
    let mut reached = BTreeSet::from([window.root.as_str()]);
    let mut waiting = vec![window.root.as_str()];
    while let Some(name) = waiting.pop() {
        let (key, inside) = window.nodes[name].widget.inside();
        for (i, child) in inside.into_iter().enumerate() {
            let mut nodes = report.at("node");
            let mut node = nodes.at(name);
            let mut list = node.at(key);
            let mut place = list.at(i);
            if !window.nodes.contains_key(child) {
                place.missing("node", child, known());
            } else if reached.insert(child) {
                waiting.push(child);
            } else {
                place.wrong(format!("`{child}` is already somewhere else in the window"));
            }
        }
    }
    for name in known().filter(|name| !reached.contains(name)) {
        report
            .at("node")
            .at(name)
            .wrong("it is in no other node's `children` or `pages`, so it is never shown");
    }
}

/// The nodes that nodes speak of are of the right sort.
fn check_names(window: &Window, report: &mut Report<'_>) {
    let of = |wanted: fn(&Widget) -> bool| -> Vec<&str> {
        let nodes = window.nodes.iter().filter(|(_, n)| wanted(&n.widget));
        nodes.map(|(name, _)| name.as_str()).collect()
    };
    let fields = of(|w| matches!(w, Widget::Field { .. }));
    let amounts = of(|w| matches!(w, Widget::Amount { .. } | Widget::Quantity { .. }));
    let pages: Vec<&str> = window
        .nodes
        .values()
        .filter(|n| matches!(n.widget, Widget::Tabs { .. }))
        .flat_map(|n| n.widget.inside().1)
        .collect();
    let mut nodes = report.at("node");
    for (name, node) in &window.nodes {
        let mut report = nodes.at(name);
        let check = |report: &mut Report<'_>, name: Option<&String>, what, known: &[&str]| {
            if let Some(name) = name.filter(|n| !known.contains(&n.as_str())) {
                report.missing(what, name, known.iter().copied());
            }
        };
        match &node.widget {
            Widget::Button {
                press: Press::Intent {
                    worn_when_shown, ..
                },
                ..
            } => check(
                &mut report.at("worn_when_shown"),
                worn_when_shown.as_ref(),
                "page",
                &pages,
            ),
            Widget::Slots(slots) => {
                check(
                    &mut report.at("search"),
                    slots.search.as_ref(),
                    "field",
                    &fields,
                );
                for (i, entry) in slots.menu.iter().enumerate() {
                    let mut menu = report.at("menu");
                    let mut at = menu.at(i);
                    check(&mut at, entry.amounts.as_ref(), "amount", &amounts);
                    check(&mut at, entry.first_when_shown.as_ref(), "page", &pages);
                }
            }
            _ => {}
        }
    }
}

/// What needs every window and theme: suspended windows, styles and spaces, and one window for each event.
pub(super) fn check_together(ui: &Ui, found: &mut Vec<Problem>) {
    let mut top = Report {
        path: Vec::new(),
        found,
    };
    if !ui.themes.contains_key(BASE) && !(ui.windows.is_empty() && ui.themes.is_empty()) {
        top.wrong(format!("there is no [theme.{BASE}]"));
    }
    let docked: Vec<&str> = ui
        .windows
        .iter()
        .filter(|(_, w)| matches!(w.place, Place::Dock { .. }))
        .map(|(id, _)| id.as_str())
        .collect();
    let mut opened: BTreeMap<Event, &str> = BTreeMap::new();
    let mut windows = top.at("window");
    for (id, window) in &ui.windows {
        let mut report = windows.at(id);
        if let Place::Center {
            opens, suspends, ..
        } = &window.place
        {
            if let Some(first) = opened.insert(*opens, id) {
                report
                    .at("opens")
                    .wrong(format!("this already opens `{first}`"));
            }
            for (i, name) in suspends.iter().enumerate() {
                if !docked.contains(&name.as_str()) {
                    let mut list = report.at("suspends");
                    list.at(i)
                        .missing("dock window", name, docked.iter().copied());
                }
            }
        }
        let mut nodes = report.at("node");
        for (name, node) in &window.nodes {
            for (theme_id, theme) in &ui.themes {
                check_looks(node, theme_id, theme, &mut nodes.at(name));
            }
        }
    }
}

fn check_looks(node: &Node, theme_id: &str, theme: &Theme, report: &mut Report<'_>) {
    let known = |style: &str| theme.styles.contains_key(style);
    if known(&node.style) {
        // What is written on a slot has styles of its own.
        let written: &[&str] = match &node.widget {
            Widget::Slots(slots) if slots.is_placed() => &["_count", "_name", "_filled"],
            Widget::Slots(_) => &["_count"],
            Widget::Line { .. } => &["_figure"],
            _ => &[],
        };
        for part in written.iter().map(|part| format!("{}{part}", node.style)) {
            if !known(&part) {
                report.at("style").wrong(format!(
                    "this also needs the style `{part}` in theme `{theme_id}`"
                ));
            }
        }
    } else {
        let what = format!("style in theme `{theme_id}` called");
        let known = theme.styles.keys().map(String::as_str);
        report.at("style").missing(&what, &node.style, known);
    }
    if let Widget::Row { gap, .. }
    | Widget::Column { gap, .. }
    | Widget::Panel { gap, .. }
    | Widget::Scroll { gap, .. }
    | Widget::List { gap, .. }
    | Widget::Choice { gap, .. }
    | Widget::Tabs { gap, .. } = &node.widget
        && let Length::Space(name) = gap
        && !theme.spaces.contains_key(name)
    {
        let what = format!("space in theme `{theme_id}` called");
        let known = theme.spaces.keys().map(String::as_str);
        report.at("gap").missing(&what, name, known);
    }
}
