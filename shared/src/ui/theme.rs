//! Themes: colours, spaces, type, frames and styles. Names inside a theme are replaced by what they stand for as it is
//! read, so a client is handed colours and points.

use super::load::{Report, unknown_key};
use super::raw::{Length, RawFont, RawInset, RawKind, RawLayer, RawLook, RawPadding, RawStyle};
use super::{Face, Side};
use std::collections::BTreeMap;

/// The theme the client starts with.
pub const BASE: &str = "base";

pub(super) const TABLES: [&str; 5] = ["color", "space", "type", "frame", "style"];

/// The colours, spaces and styles a client draws by name: every theme has them all, and may have more.
pub const COLORS: &[&str] = &[
    "text",
    "dim",
    "label",
    "amber",
    "better",
    "worse",
    "outline",
    "steel",
    "highlight",
    "bezel_top",
    "bezel_mid",
    "bezel_bottom",
    "face",
    "slot",
    "slot_edge",
    "title_bar",
    "screen",
    "life",
    "adrenaline",
    "run",
    "charge",
    "line",
    "chat_player",
    "chat_npc",
    "chat_world",
    "chat_party",
    "chat_whisper",
    "chat_game",
    "name_npc",
    "name_object",
    "name_item",
    "count_1",
    "count_100k",
    "count_10m",
    "count_1b",
    "count_1t",
    "missing",
];
pub const SPACES: &[&str] = &["tight", "gap", "pad"];
pub const STYLES: &[&str] = &[
    "plain",
    "label",
    "title",
    "note",
    "panel",
    "screen",
    "board",
    "menu",
    "tooltip",
    "button",
    "field",
    "field_hint",
    "check",
    "check_box",
    "check_tick",
    "scroll_bar",
    "scroll_bar_grabber",
    "separator",
    "price",
    "price_mark",
    "warning",
    "padded",
    "card",
    "inset",
    "notice",
    "chat_line",
    "chat_input",
    "chat_input_caret",
    "chat_send",
    "window",
    "title_bar",
    "window_title",
    "tab",
    "ribbon_cell",
    "ribbon_cell_closed",
    "edit_outline",
    "handle",
    "close",
    "title_bar_close",
    "menu_header",
    "menu_row",
    "shade",
    "shade_lock",
    "shade_keyhole",
    "shade_status",
    "slot",
    "slot_count",
    "gear_slot",
    "gear_slot_count",
    "gear_slot_name",
    "gear_slot_filled",
    "line",
    "line_figure",
    "quest_new",
    "quest_active",
    "quest_done",
    "heading",
    "ability_cell",
    "ability_edge",
    "ability_wait",
    "ability_flash",
    "ability_lock",
    "ability_attack",
    "ability_strength",
    "ability_defence",
    "ability_constitution",
    "ability_ranged",
    "ability_implant",
    "ability_pip",
    "vital_mark",
    "xp_ring",
    "xp_ring_empty",
    "meter",
    "skill_bar_empty",
    "skill_bar_full",
    "slot_selected",
    "drag_source",
    "drag_target",
    "unavailable",
    "unavailable_mark",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theme {
    pub colors: BTreeMap<String, Color>,
    pub spaces: BTreeMap<String, u32>,
    pub fonts: BTreeMap<String, Font>,
    /// Layers from the bottom up.
    pub frames: BTreeMap<String, Vec<Layer>>,
    pub styles: BTreeMap<String, Style>,
}

/// Red, green, blue and alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 4]);

impl Color {
    /// `#rrggbb` or `#rrggbbaa`.
    pub fn parse(text: &str) -> Option<Color> {
        let digits = text.strip_prefix('#')?;
        if !digits.is_ascii() || ![6, 8].contains(&digits.len()) {
            return None;
        }
        let part = |i: usize| {
            let pair = digits.get(i * 2..i * 2 + 2).unwrap_or("ff");
            // A sign would be read as part of a number.
            let plain = pair.bytes().all(|b| b.is_ascii_hexdigit());
            plain.then(|| u8::from_str_radix(pair, 16).ok()).flatten()
        };
        Some(Color([part(0)?, part(1)?, part(2)?, part(3)?]))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub face: Face,
    pub size: u32,
    pub tracking: f64,
    pub caps: bool,
    pub outline: Option<Outline>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    pub color: Color,
    pub width: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub inset: Padding,
    pub fades: bool,
    pub paint: Paint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Paint {
    Fill {
        color: Option<Color>,
        /// With `color`, a gradient from top to bottom.
        color_bottom: Option<Color>,
        edge: Option<(Color, u32)>,
        radius: u32,
    },
    Shadow {
        color: Color,
        size: u32,
        radius: u32,
    },
    Image {
        image: String,
        corner: u32,
    },
    Bar {
        color: Color,
        side: Side,
        size: u32,
    },
    Dash {
        color: Color,
        dash: u32,
        width: u32,
    },
}

/// How something looks; what is `None` is left as it was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// By name, in `Theme::fonts`.
    pub font: Option<String>,
    pub color: Option<Color>,
    /// By name, in `Theme::frames`.
    pub frame: Option<String>,
    pub padding: Option<Padding>,
}

/// Points in from the sides, and from the top and bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Padding {
    pub x: u32,
    pub y: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Hover,
    Pressed,
    HoverPressed,
    Disabled,
    Focus,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub plain: Look,
    pub states: BTreeMap<State, Look>,
}

impl Style {
    /// How it looks in `state`: what the state leaves out is as in the plain form, and hovered while pressed looks
    /// pressed. A `focus` frame goes over the plain one, so it is only there if the state names one.
    pub fn look(&self, state: State) -> Look {
        let own = self.states.get(&state);
        let base = match (state, own) {
            (State::HoverPressed, None) => return self.look(State::Pressed),
            _ => &self.plain,
        };
        let own = own.cloned().unwrap_or_default();
        let under = |frame: &Option<String>| frame.clone().filter(|_| state != State::Focus);
        Look {
            font: own.font.or_else(|| base.font.clone()),
            color: own.color.or(base.color),
            frame: own.frame.or_else(|| under(&base.frame)),
            padding: own.padding.or(base.padding),
        }
    }
}

impl Theme {
    pub(super) fn read(mut table: toml::Table, report: &mut Report<'_>) -> Option<Theme> {
        let before = report.found.len();
        for key in table.keys().filter(|k| !TABLES.contains(&k.as_str())) {
            unknown_key(report, key, &TABLES, "a theme");
        }
        let mut theme = Theme::default();
        // Each table uses the ones before it. One that is not read is not complained of again where it is used.
        each(&mut table, "color", report, |name, value, report| {
            let color = value.as_str().and_then(Color::parse);
            if color.is_none() {
                report.wrong("a colour is written `#rrggbb` or `#rrggbbaa`");
            }
            theme.colors.insert(name, color.unwrap_or(Color([0; 4])));
        });
        each(&mut table, "space", report, |name, value, report| {
            let space = value.as_integer().and_then(|n| u32::try_from(n).ok());
            if space.is_none() {
                report.wrong("expected points");
            }
            theme.spaces.insert(name, space.unwrap_or(0));
        });
        let mut fonts = BTreeMap::new();
        each(&mut table, "type", report, |name, value, report| {
            fonts.insert(name, theme.read_font(value, report));
        });
        let mut frames = BTreeMap::new();
        each(&mut table, "frame", report, |name, value, report| {
            frames.insert(name, theme.read_frame(value, report));
        });
        let known = |map: &[String], name: &str| map.iter().any(|n| n == name);
        let names: [Vec<String>; 2] = [
            fonts.keys().cloned().collect(),
            frames.keys().cloned().collect(),
        ];
        let mut styles = BTreeMap::new();
        each(&mut table, "style", report, |name, value, report| {
            let Some(style) = theme.read_style(value, report) else {
                styles.insert(name, Style::default());
                return;
            };
            for look in std::iter::once(&style.plain).chain(style.states.values()) {
                for (key, wanted, names) in [
                    ("type", &look.font, &names[0]),
                    ("frame", &look.frame, &names[1]),
                ] {
                    if let Some(wanted) = wanted.as_ref().filter(|w| !known(names, w)) {
                        let names = names.iter().map(String::as_str);
                        report.at(key).missing(key, wanted, names);
                    }
                }
            }
            styles.insert(name, style);
        });
        complete(report, "color", COLORS, theme.colors.keys());
        complete(report, "space", SPACES, theme.spaces.keys());
        complete(report, "style", STYLES, styles.keys());
        theme.fonts = fonts
            .into_iter()
            .filter_map(|(k, v)| Some((k, v?)))
            .collect();
        theme.frames = frames
            .into_iter()
            .filter_map(|(k, v)| Some((k, v?)))
            .collect();
        theme.styles = styles;
        (report.found.len() == before).then_some(theme)
    }

    fn color(&self, written: Option<String>, key: &str, report: &mut Report<'_>) -> Option<Color> {
        let written = written?;
        let mut report = report.at(key);
        if written.starts_with('#') {
            let color = Color::parse(&written);
            if color.is_none() {
                report.wrong("a colour is written `#rrggbb` or `#rrggbbaa`, or is a name");
            }
            return color;
        }
        let color = self.colors.get(&written).copied();
        if color.is_none() {
            let known = self.colors.keys().map(String::as_str);
            report.missing("color", &written, known);
        }
        color
    }

    fn length(&self, length: &Length, report: &mut Report<'_>) -> u32 {
        match length {
            Length::Points(points) => *points,
            Length::Space(name) => self.spaces.get(name).copied().unwrap_or_else(|| {
                let known = self.spaces.keys().map(String::as_str);
                report.missing("space", name, known);
                0
            }),
        }
    }

    fn read_font(&self, value: toml::Value, report: &mut Report<'_>) -> Option<Font> {
        let table = report.table(value)?;
        let raw: RawFont = report.read(table)?;
        let face = report.need(raw.face, "face");
        let size = report.need(raw.size, "size");
        let tracking = raw.tracking.unwrap_or(0.0);
        if !tracking.is_finite() {
            report.at("tracking").wrong("expected points");
        }
        let color = self.color(raw.outline_color, "outline_color", report);
        let outline = match (color, raw.outline) {
            (Some(color), Some(width)) => Some(Outline { color, width }),
            (None, None) => None,
            _ => {
                report.wrong("`outline` and `outline_color` go together");
                None
            }
        };
        Some(Font {
            face: face?,
            size: size?,
            tracking,
            caps: raw.caps.unwrap_or(false),
            outline,
        })
    }

    fn read_frame(&self, value: toml::Value, report: &mut Report<'_>) -> Option<Vec<Layer>> {
        let toml::Value::Array(layers) = value else {
            return Some(vec![self.read_layer(value, report)?]);
        };
        if layers.is_empty() {
            report.wrong("a frame has at least one layer");
        }
        let read = layers
            .into_iter()
            .enumerate()
            .map(|(i, layer)| self.read_layer(layer, &mut report.at(i)));
        // Every layer is read before giving up, so that all their problems are told.
        read.collect::<Vec<_>>().into_iter().collect()
    }

    fn read_layer(&self, value: toml::Value, report: &mut Report<'_>) -> Option<Layer> {
        let before = report.found.len();
        let table = report.table(value)?;
        let keys: Vec<String> = table.keys().cloned().collect();
        let raw: RawLayer = report.read(table)?;
        let kind = report.need(raw.kind, "kind")?;
        let (name, own): (&str, &[&str]) = match kind {
            RawKind::Fill => (
                "fill",
                &["color", "color_bottom", "edge", "width", "radius"],
            ),
            RawKind::Shadow => ("shadow", &["color", "size", "radius"]),
            RawKind::Image => ("image", &["image", "corner"]),
            RawKind::Bar => ("bar", &["color", "side", "size"]),
            RawKind::Dash => ("dash", &["color", "dash", "width"]),
        };
        for key in &keys {
            if !["kind", "inset", "fades"].contains(&key.as_str()) && !own.contains(&key.as_str()) {
                unknown_key(report, key, own, &format!("the layer `{name}`"));
            }
        }
        let color = self.color(raw.color, "color", report);
        let bottom = self.color(raw.color_bottom, "color_bottom", report);
        let edge = self.color(raw.edge, "edge", report);
        if report.found.len() > before {
            return None;
        }
        let radius = raw.radius.unwrap_or(0);
        let paint = match kind {
            RawKind::Fill => {
                if color.is_none() && (edge.is_none() || bottom.is_some()) {
                    report.wrong("a fill has a `color`, an `edge` or both");
                }
                if edge.is_none() && raw.width.is_some() {
                    report.at("width").wrong("`width` is that of an `edge`");
                }
                Paint::Fill {
                    color,
                    color_bottom: bottom,
                    edge: edge.map(|edge| (edge, raw.width.unwrap_or(1))),
                    radius,
                }
            }
            RawKind::Shadow => Paint::Shadow {
                color: report.need(color, "color")?,
                size: report.need(raw.size, "size")?,
                radius,
            },
            RawKind::Image => Paint::Image {
                image: report.need(raw.image, "image")?,
                corner: report.need(raw.corner, "corner")?,
            },
            RawKind::Bar => Paint::Bar {
                color: report.need(color, "color")?,
                side: report.need(raw.side, "side")?,
                size: report.need(raw.size, "size")?,
            },
            RawKind::Dash => Paint::Dash {
                color: report.need(color, "color")?,
                dash: report.need(raw.dash, "dash")?,
                width: raw.width.unwrap_or(1),
            },
        };
        Some(Layer {
            inset: match raw.inset {
                None => Padding { x: 0, y: 0 },
                Some(RawInset::All(all)) => Padding { x: all, y: all },
                Some(RawInset::Each([x, y])) => Padding { x, y },
            },
            fades: raw.fades.unwrap_or(false),
            paint,
        })
    }

    fn read_style(&self, value: toml::Value, report: &mut Report<'_>) -> Option<Style> {
        let table = report.table(value)?;
        let raw: RawStyle = report.read(table)?;
        let plain = RawLook {
            r#type: raw.r#type,
            color: raw.color,
            frame: raw.frame,
            padding: raw.padding,
        };
        let plain = self.look(plain, report);
        let mut states = BTreeMap::new();
        for (state, key, look) in [
            (State::Hover, "hover", raw.hover),
            (State::Pressed, "pressed", raw.pressed),
            (State::HoverPressed, "hover_pressed", raw.hover_pressed),
            (State::Disabled, "disabled", raw.disabled),
            (State::Focus, "focus", raw.focus),
        ] {
            if let Some(look) = look {
                states.insert(state, self.look(look, &mut report.at(key)));
            }
        }
        Some(Style { plain, states })
    }

    fn look(&self, raw: RawLook, report: &mut Report<'_>) -> Look {
        let padding = raw.padding.map(|padding| {
            let mut report = report.at("padding");
            let [x, y] = match &padding {
                RawPadding::All(all) => [all, all],
                RawPadding::Each([x, y]) => [x, y],
            };
            Padding {
                x: self.length(x, &mut report),
                y: self.length(y, &mut report),
            }
        });
        Look {
            font: raw.r#type,
            color: self.color(raw.color, "color", report),
            frame: raw.frame,
            padding,
        }
    }
}

/// Hand each entry of one of the theme's tables to `read`, with a report that stands at it.
fn each(
    theme: &mut toml::Table,
    key: &str,
    report: &mut Report<'_>,
    mut read: impl FnMut(String, toml::Value, &mut Report<'_>),
) {
    let Some(value) = theme.remove(key) else {
        return;
    };
    let mut report = report.at(key);
    for (name, value) in report.table(value).unwrap_or_default() {
        let mut report = report.at(&name);
        if report.name(&name) {
            read(name, value, &mut report);
        }
    }
}

/// Every name a client draws by is there.
fn complete<'a>(
    report: &mut Report<'_>,
    table: &str,
    wanted: &[&str],
    there: impl Iterator<Item = &'a String>,
) {
    let there: Vec<&str> = there.map(String::as_str).collect();
    let left: Vec<&str> = wanted
        .iter()
        .copied()
        .filter(|name| !there.contains(name))
        .collect();
    if !left.is_empty() {
        report.wrong(format!("no {table} for {}", left.join(", ")));
    }
}
