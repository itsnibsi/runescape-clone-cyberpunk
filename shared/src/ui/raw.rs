//! `content/ui/*.toml` as written: every key optional, so that a wrong or missing one can be named. The schema is made
//! from these types; the rules between keys are in `window.rs` and `theme.rs`.

use super::{
    Action, Align, Condition, Data, Event, Extra, Face, Icon, Intent, Picture, Placement, Side,
};
use serde::Deserialize;
use std::collections::BTreeMap;

/// One file: windows and themes by name.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    dead_code,
    reason = "the shape of a file, for its schema; it is read a table at a time"
)]
pub struct RawFile {
    #[serde(default)]
    window: BTreeMap<String, RawWindow>,
    #[serde(default)]
    theme: BTreeMap<String, RawTheme>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawWindow {
    /// `dock`: the player moves it. `center`: the server opens it.
    #[cfg_attr(feature = "schema", schemars(required))]
    pub place: Option<Placement>,
    /// The top node.
    #[cfg_attr(feature = "schema", schemars(required))]
    pub root: Option<String>,
    pub title: Option<String>,
    pub icon: Option<Icon>,
    /// Smallest width and height, in points.
    pub min: Option<[u32; 2]>,
    pub max: Option<[u32; 2]>,
    /// Where it starts, as `[x, y, width, height]`.
    pub home: Option<[u32; 4]>,
    /// What the server sends that opens it.
    pub opens: Option<Event>,
    /// What is sent when the player closes it.
    pub on_close: Option<Intent>,
    /// Dock windows that are dead while this is open.
    pub suspends: Option<Vec<String>>,
    /// The nodes by name, joined by `children` and `pages`.
    #[cfg_attr(feature = "schema", schemars(required))]
    pub node: Option<BTreeMap<String, RawNode>>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RawType {
    Row,
    Column,
    Panel,
    Scroll,
    Tabs,
    Label,
    Button,
    Field,
    Amount,
    Slots,
    List,
    Picture,
    Line,
    Choice,
    Dropdown,
    Cycle,
    Separator,
    Price,
    Quantity,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawNode {
    #[cfg_attr(feature = "schema", schemars(required))]
    pub r#type: Option<RawType>,
    /// Points, `"fit"` (the natural size) or `"fill"` (a share of what is left).
    pub width: Option<RawSize>,
    pub height: Option<RawSize>,
    /// A style of the theme; without one, the style named after the type.
    pub style: Option<String>,
    /// What pointing at it says.
    pub tip: Option<String>,
    pub children: Option<Vec<String>>,
    /// Points or a `space` name.
    pub gap: Option<Length>,
    pub pages: Option<Vec<String>>,
    pub titles: Option<Vec<String>>,
    /// What pointing at each choice says.
    pub tips: Option<Vec<String>>,
    pub text: Option<String>,
    pub icon: Option<Icon>,
    pub picture: Option<Picture>,
    pub intent: Option<Intent>,
    pub r#do: Option<Action>,
    /// `deposit_all` banks what is worn while this page is shown.
    pub worn_when_shown: Option<String>,
    pub clear: Option<bool>,
    pub choices: Option<Vec<RawChoice>>,
    /// What it shows: items, words or an amount of Scrip, as the game says them.
    pub bind: Option<Data>,
    /// The side of a slot with its margin, in points.
    pub cell: Option<u32>,
    /// Slots or rows of a list side by side, or, of slots, `"auto"` for as many as fit.
    pub across: Option<RawAcross>,
    /// A picture of where each named slot sits, a string a row, `-` for a gap.
    pub places: Option<Vec<String>>,
    pub rows: Option<u32>,
    pub flush: Option<bool>,
    pub drag: Option<Intent>,
    pub menu: Option<Vec<RawEntry>>,
    /// The `field` whose text is looked for.
    pub search: Option<String>,
    pub tooltip_extras: Option<Vec<Extra>>,
    /// Where its words, or the buttons of its pages, stand.
    pub align: Option<Align>,
    /// Asks for the width of its words, however long, instead of cutting them short.
    pub whole: Option<bool>,
    /// Goes on to another line where there is no room.
    pub wraps: Option<bool>,
    /// Takes no room while there is nothing to say.
    pub hides: Option<bool>,
    /// Written after the number of a price.
    pub unit: Option<String>,
    /// The least width of the button of each page, in points.
    pub title_width: Option<u32>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawEntry {
    /// The words before the item's name; `{action}` is the item's own action.
    pub verb: Option<String>,
    pub intent: Option<Intent>,
    pub r#do: Option<Action>,
    /// The `amount` node that says how many.
    pub amounts: Option<String>,
    pub when: Option<Condition>,
    /// First in the menu while this page is shown.
    pub first_when_shown: Option<String>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged, expecting = "expected points, \"fit\" or \"fill\"")]
pub enum RawSize {
    Points(u32),
    Rule(SizeRule),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeRule {
    Fit,
    Fill,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged, expecting = "expected a number of slots or \"auto\"")]
pub enum RawAcross {
    Slots(u32),
    Auto(AutoWord),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoWord {
    Auto,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged, expecting = "expected numbers or \"all\"")]
pub enum RawChoice {
    Count(u32),
    All(AllWord),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AllWord {
    All,
}

/// Points, or the name of a `space` of the theme.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged, expecting = "expected points or the name of a space")]
pub enum Length {
    Points(u32),
    Space(String),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    dead_code,
    reason = "the shape of a theme, for its schema; it is read an entry at a time"
)]
pub struct RawTheme {
    /// `#rrggbb` or `#rrggbbaa`.
    #[serde(default)]
    color: BTreeMap<String, String>,
    /// Distances in points.
    #[serde(default)]
    space: BTreeMap<String, u32>,
    #[serde(default)]
    r#type: BTreeMap<String, RawFont>,
    #[serde(default)]
    frame: BTreeMap<String, RawFrame>,
    #[serde(default)]
    style: BTreeMap<String, RawStyle>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawFont {
    #[cfg_attr(feature = "schema", schemars(required))]
    pub face: Option<Face>,
    #[cfg_attr(feature = "schema", schemars(required))]
    pub size: Option<u32>,
    /// Extra points between letters.
    pub tracking: Option<f64>,
    /// Everything in capitals.
    pub caps: Option<bool>,
    /// The width of a line round each letter, in points.
    pub outline: Option<u32>,
    pub outline_color: Option<String>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Deserialize)]
#[serde(untagged, expecting = "expected points, or two of them as [x, y]")]
pub enum RawInset {
    All(u32),
    Each([u32; 2]),
}

/// One layer, or several from the bottom up.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(untagged)]
#[allow(
    dead_code,
    reason = "the shape of a frame, for its schema; each layer is read by itself"
)]
pub enum RawFrame {
    One(RawLayer),
    Many(Vec<RawLayer>),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RawKind {
    Fill,
    Shadow,
    Image,
    Bar,
    Dash,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawLayer {
    #[cfg_attr(feature = "schema", schemars(required))]
    pub kind: Option<RawKind>,
    /// Points in from the edge, or `[x, y]`: from the sides, and from the top and bottom.
    pub inset: Option<RawInset>,
    /// Fainter with the player's window opacity.
    pub fades: Option<bool>,
    pub color: Option<String>,
    /// Makes a gradient, `color` at the top.
    pub color_bottom: Option<String>,
    pub edge: Option<String>,
    pub width: Option<u32>,
    pub radius: Option<u32>,
    pub size: Option<u32>,
    /// A picture's name; each client has its own files.
    pub image: Option<String>,
    /// The part of the picture that is a corner and is not stretched, in points.
    pub corner: Option<u32>,
    pub side: Option<Side>,
    pub dash: Option<u32>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Deserialize)]
#[serde(
    untagged,
    expecting = "expected points, the name of a space, or two of them as [x, y]"
)]
pub enum RawPadding {
    All(Length),
    Each([Length; 2]),
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawLook {
    pub r#type: Option<String>,
    pub color: Option<String>,
    pub frame: Option<String>,
    pub padding: Option<RawPadding>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RawStyle {
    pub r#type: Option<String>,
    pub color: Option<String>,
    pub frame: Option<String>,
    pub padding: Option<RawPadding>,
    pub hover: Option<RawLook>,
    pub pressed: Option<RawLook>,
    pub hover_pressed: Option<RawLook>,
    pub disabled: Option<RawLook>,
    pub focus: Option<RawLook>,
}
