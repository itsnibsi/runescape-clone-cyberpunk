//! `content/ui` for GDScript: read and checked by `shared::ui`, handed over with every name replaced by what it stands
//! for, so that the client only draws.

use crate::numeric::usize_i64;
use godot::prelude::*;
use shared::content::{ContentError, load_defs};
use shared::ui::{
    Across, Args, Asked, Choice, Choosing, Color as Rgba, Data, Does, Entry, Font, Layer, Length,
    Look, Node, Offer, Padding, Paint, Place, Placement, Press, Size, Slots, State, Style, Theme,
    Ui, Widget, Window, load_ui_texts, read_ui_texts, resolve_menu,
};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct UiFiles {
    base: Base<RefCounted>,
    ui: Ui,
    /// How many slots each kind of data has.
    slots: BTreeMap<Data, usize>,
    last_error: String,
}

#[godot_api]
impl UiFiles {
    /// Read every interface file under the content directory `path`. `false` and `last_error()` if any is broken; what
    /// was read before stays.
    #[func]
    fn load(&mut self, path: GString) -> bool {
        self.read(&path.to_string(), None)
    }

    /// The same with `text` as one more file called `file`, or in the place of the one with that name: a window that is
    /// not saved, or one that is only for a test.
    #[func]
    fn load_with(&mut self, path: GString, file: GString, text: GString) -> bool {
        self.read(
            &path.to_string(),
            Some((file.to_string(), text.to_string())),
        )
    }

    #[func]
    fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
    }

    /// What the slots `node` of `window` offer for one item, the left click's choice first: `[{verb, do, intent, args,
    /// typed_in}]`, empty for what does not apply. `typed_in` is the `amount` node to ask for an amount, which is then the
    /// `amount` of `args`. `asked` is `{slot, item, actions, wearable, sellable, amounts, shown}`: the item's actions, whether it
    /// has a gear slot and whether a shop would buy it, the amount picked in each `amount` node, and the pages on show.
    #[func]
    fn menu(&self, window: GString, node: GString, asked: VarDictionary) -> VarArray {
        let offers = self.offers(&window.to_string(), &node.to_string(), &asked);
        if offers.is_none() {
            godot_warn!("UiFiles.menu: no such window, or not enough said: {asked}");
        }
        let offers = offers.unwrap_or_default();
        offers.iter().map(|o| offer(o).to_variant()).collect()
    }

    #[func]
    fn windows(&self) -> PackedStringArray {
        let ids = self.ui.windows.keys();
        ids.map(|id| GString::from(id.as_str())).collect()
    }

    /// A window as `{place, root, nodes: {name: node}}` with, docked, `title`, `icon`, `min`, `max` (zero for none) and
    /// `home`; centered, `opens`, `on_close` and `suspends`. A node is `{type, width, height, style, tip}` and its type's own
    /// keys, all there; a size is points, `"fit"` or `"fill"`. Empty if there is no such window.
    #[func]
    fn window(&self, id: GString) -> VarDictionary {
        self.ui
            .windows
            .get(&id.to_string())
            .map(|window| self.describe(window))
            .unwrap_or_default()
    }

    /// A theme as `{color: {name: Color}, space: {name: points}, type: {name: {face, size, tracking, caps, outline,
    /// outline_color}}, frame: {name: [layer, ...]}, style: {name: {plain: look, hover: look, ...}}}`; empty if there is
    /// no such theme. A look is `{type, color, frame, padding: Vector2}`, without what it does not say.
    #[func]
    fn theme(&self, id: GString) -> VarDictionary {
        self.ui
            .themes
            .get(&id.to_string())
            .map(theme)
            .unwrap_or_default()
    }
}

impl UiFiles {
    pub fn holding(ui: Ui, slots: BTreeMap<Data, usize>) -> Gd<UiFiles> {
        Gd::from_init_fn(|base| UiFiles {
            base,
            ui,
            slots,
            last_error: String::new(),
        })
    }

    fn offers(&self, window: &str, node: &str, asked: &VarDictionary) -> Option<Vec<Offer>> {
        let window = self.ui.windows.get(window)?;
        let actions = texts(asked, "actions")?;
        let shown = texts(asked, "shown")?;
        let picked: VarDictionary = asked.get("amounts")?.try_to().ok()?;
        let amounts: Option<Vec<(String, u32)>> = picked
            .iter_shared()
            .map(|(name, amount)| {
                let amount = u32::try_from(amount.try_to::<i64>().ok()?).ok()?;
                Some((name.try_to::<GString>().ok()?.to_string(), amount))
            })
            .collect();
        let asked = Asked {
            slot: u8::try_from(asked.get("slot")?.try_to::<i64>().ok()?).ok()?,
            item: u32::try_from(asked.get("item")?.try_to::<i64>().ok()?).ok()?,
            actions: &actions,
            wearable: asked.get("wearable")?.try_to().ok()?,
            sellable: asked.get("sellable")?.try_to().ok()?,
            amounts: &amounts?,
            shown: &shown,
        };
        Some(resolve_menu(window, node, &asked))
    }

    fn read(&mut self, root: &str, extra: Option<(String, String)>) -> bool {
        self.last_error.clear();
        match read(Path::new(root), extra) {
            Ok((ui, slots)) => {
                self.ui = ui;
                self.slots = slots;
            }
            Err(errors) => {
                let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
                self.last_error = lines.join("\n");
            }
        }
        self.last_error.is_empty()
    }

    fn describe(&self, window: &Window) -> VarDictionary {
        let mut out = match &window.place {
            Place::Dock {
                title,
                icon,
                min,
                max,
                home,
            } => vdict! {
                "place" => Placement::Dock.name(),
                "title" => title.as_str(),
                "icon" => icon.name(),
                "min" => vector(*min),
                "max" => vector(max.unwrap_or_default()),
                "home" => Rect2::new(vector([home[0], home[1]]), vector([home[2], home[3]])),
            },
            Place::Center {
                opens,
                on_close,
                suspends,
            } => vdict! {
                "place" => Placement::Center.name(),
                "opens" => opens.name(),
                "on_close" => on_close.name(),
                "suspends" => &strings(suspends),
            },
        };
        out.set("root", window.root.as_str());
        out.set(
            "nodes",
            &named(&window.nodes, |n| self.node(n).to_variant()),
        );
        out
    }

    fn node(&self, node: &Node) -> VarDictionary {
        let mut out = match &node.widget {
            Widget::Row { children, gap } => stack("row", children, gap),
            Widget::Column { children, gap } => stack("column", children, gap),
            Widget::Panel { children, gap } => stack("panel", children, gap),
            Widget::Scroll { children, gap } => stack("scroll", children, gap),
            Widget::Tabs {
                pages,
                align,
                gap,
                title_width,
            } => {
                let (pages, titles): (Vec<_>, Vec<_>) = pages.iter().cloned().unzip();
                vdict! {
                    "type" => "tabs",
                    "pages" => &strings(&pages),
                    "titles" => &strings(&titles),
                    "align" => align.name(),
                    "gap" => &length(gap),
                    "title_width" => i64::from(*title_width),
                }
            }
            Widget::Label {
                text,
                bind,
                align,
                hides,
                whole,
            } => vdict! {
                "type" => "label",
                "text" => text.as_str(),
                "bind" => bind.map_or("", |bind| bind.name()),
                "align" => align.name(),
                "hides" => *hides,
                "whole" => *whole,
            },
            Widget::List { bind, across, gap } => vdict! {
                "type" => "list",
                "bind" => bind.name(),
                "across" => i64::from(*across),
                "gap" => &length(gap),
            },
            Widget::Picture(picture) => {
                vdict! { "type" => "picture", "picture" => picture.name() }
            }
            Widget::Line { text, bind, wraps } => vdict! {
                "type" => "line",
                "text" => text.as_str(),
                "bind" => bind.name(),
                "wraps" => *wraps,
                "hides" => false,
            },
            Widget::Choice {
                show,
                bind,
                titles,
                tips,
                gap,
            } => vdict! {
                "type" => match show {
                    Choosing::Buttons { .. } => "choice",
                    Choosing::Dropdown => "dropdown",
                    Choosing::Cycle => "cycle",
                },
                "bind" => bind.name(),
                "titles" => &strings(titles),
                "tips" => &strings(tips),
                "across" => match show {
                    Choosing::Buttons { across } => i64::from(*across),
                    _ => 1,
                },
                "gap" => &length(gap),
            },
            Widget::Separator => vdict! { "type" => "separator" },
            Widget::Price {
                text,
                unit,
                bind,
                hides,
            } => vdict! {
                "type" => "price",
                "text" => text.as_str(),
                "unit" => unit.as_str(),
                "bind" => bind.name(),
                "hides" => *hides,
            },
            Widget::Button { text, icon, press } => {
                let mut out = pressed(press);
                out.set("type", "button");
                out.set("text", text.as_deref().unwrap_or_default());
                out.set("icon", icon.map_or("", |icon| icon.name()));
                out
            }
            Widget::Field { hint, clear } => {
                vdict! { "type" => "field", "text" => hint.as_str(), "clear" => *clear }
            }
            Widget::Amount { text, choices } => {
                vdict! { "type" => "amount", "text" => text.as_str(), "choices" => &amounts(choices) }
            }
            Widget::Quantity { text, choices } => {
                vdict! { "type" => "quantity", "text" => text.as_str(), "choices" => &amounts(choices) }
            }
            Widget::Slots(slots) => self.slots(slots),
        };
        for (key, size) in [("width", node.width), ("height", node.height)] {
            out.set(
                key,
                &match size {
                    Size::Fit => "fit".to_variant(),
                    Size::Fill => "fill".to_variant(),
                    Size::Points(points) => i64::from(points).to_variant(),
                },
            );
        }
        out.set("style", node.style.as_str());
        out.set("tip", node.tip.as_str());
        out
    }

    /// `count` is how many slots the container has; `across` is 0 for as many as fit; `places` is rows of slot numbers, -1
    /// for a gap, and empty unless the slots are placed.
    fn slots(&self, slots: &Slots) -> VarDictionary {
        let (across, rows) = match slots.across {
            Across::Fixed { across, rows } => (across, rows),
            _ => (0, 0),
        };
        let places: VarArray = match &slots.across {
            Across::Places(rows) => rows.iter().map(|row| places(row).to_variant()).collect(),
            _ => VarArray::new(),
        };
        let menu: VarArray = slots.menu.iter().map(|e| entry(e).to_variant()).collect();
        let extras: PackedStringArray = slots
            .tooltip_extras
            .iter()
            .map(|extra| GString::from(extra.name()))
            .collect();
        let count = self.slots.get(&slots.bind).copied().unwrap_or_default();
        vdict! {
            "type" => "slots",
            "bind" => slots.bind.name(),
            "count" => usize_i64(count),
            "cell" => i64::from(slots.cell),
            "across" => i64::from(across),
            "rows" => i64::from(rows),
            "places" => &places,
            "flush" => slots.flush,
            "drag" => slots.drag.map_or("", |drag| drag.name()),
            "menu" => &menu,
            "search" => slots.search.as_deref().unwrap_or_default(),
            "tooltip_extras" => &extras,
        }
    }
}

fn texts(asked: &VarDictionary, key: &str) -> Option<Vec<String>> {
    let list: PackedStringArray = asked.get(key)?.try_to().ok()?;
    Some(list.as_slice().iter().map(ToString::to_string).collect())
}

fn offer(offer: &Offer) -> VarDictionary {
    let mut out = match &offer.does {
        Does::Client(action) => vdict! {
            "do" => action.name(), "intent" => "", "args" => &VarDictionary::new(), "typed_in" => ""
        },
        Does::Send {
            intent,
            args,
            typed_in,
        } => vdict! {
            "do" => "",
            "intent" => intent.name(),
            "args" => &args_out(args),
            "typed_in" => typed_in.as_deref().unwrap_or_default(),
        },
    };
    out.set("verb", offer.verb.as_str());
    out
}

fn args_out(args: &Args) -> VarDictionary {
    let mut out = VarDictionary::new();
    let numbers = [
        ("slot", args.slot.map(i64::from)),
        ("item", args.item.map(i64::from)),
        ("amount", args.amount.map(i64::from)),
        ("from", args.from.map(i64::from)),
        ("to", args.to.map(i64::from)),
    ];
    for (key, value) in numbers {
        if let Some(value) = value {
            out.set(key, value);
        }
    }
    if let Some(worn) = args.worn {
        out.set("worn", worn);
    }
    if let Some(action) = &args.action {
        out.set("action", action.as_str());
    }
    out
}

/// `None` if one is not known, or not a value it can have.
pub fn args_in(given: &VarDictionary) -> Option<Args> {
    let mut args = Args::default();
    for (key, value) in given.iter_shared() {
        let key = key.try_to::<GString>().ok()?.to_string();
        match key.as_str() {
            "worn" => args.worn = Some(value.try_to().ok()?),
            "action" => args.action = Some(value.try_to::<GString>().ok()?.to_string()),
            number => {
                let value: i64 = value.try_to().ok()?;
                match number {
                    "slot" => args.slot = Some(u8::try_from(value).ok()?),
                    "from" => args.from = Some(u8::try_from(value).ok()?),
                    "to" => args.to = Some(u8::try_from(value).ok()?),
                    "item" => args.item = Some(u32::try_from(value).ok()?),
                    "amount" => args.amount = Some(u32::try_from(value).ok()?),
                    _ => return None,
                }
            }
        }
    }
    Some(args)
}

type Read = (Ui, BTreeMap<Data, usize>);

fn read(root: &Path, extra: Option<(String, String)>) -> Result<Read, Vec<ContentError>> {
    let defs = load_defs(root)?;
    let mut texts = read_ui_texts(root)?;
    if let Some((file, text)) = extra {
        texts.retain(|(name, _)| *name != file);
        texts.push((file, text));
    }
    let texts: Vec<(&str, &str)> = texts.iter().map(|(l, t)| (&**l, &**t)).collect();
    let ui = load_ui_texts(&texts, &defs.containers)?;
    let slots = Data::slot_counts(&defs.containers);
    Ok((ui, slots))
}

/// A gap is points, or the name of a space of the theme in use.
fn length(gap: &Length) -> Variant {
    match gap {
        Length::Points(points) => i64::from(*points).to_variant(),
        Length::Space(name) => name.to_variant(),
    }
}

fn stack(kind: &str, children: &[String], gap: &Length) -> VarDictionary {
    vdict! { "type" => kind, "children" => &strings(children), "gap" => &length(gap) }
}

fn amounts(choices: &[Choice]) -> PackedInt64Array {
    let choices = choices.iter().map(|choice| i64::from(choice.amount()));
    choices.collect()
}

/// `{intent, do, worn_when_shown}`, each empty if it is not said.
fn pressed(press: &Press) -> VarDictionary {
    let (intent, action, worn) = match press {
        Press::Intent {
            intent,
            worn_when_shown,
        } => (intent.name(), "", worn_when_shown.as_deref()),
        Press::Do(action) => ("", action.name(), None),
    };
    vdict! { "intent" => intent, "do" => action, "worn_when_shown" => worn.unwrap_or_default() }
}

fn entry(entry: &Entry) -> VarDictionary {
    let mut out = pressed(&entry.press);
    out.set("verb", entry.verb.as_str());
    out.set("amounts", entry.amounts.as_deref().unwrap_or_default());
    out.set("when", entry.when.map_or("", |when| when.name()));
    out.set(
        "first_when_shown",
        entry.first_when_shown.as_deref().unwrap_or_default(),
    );
    out
}

fn places(row: &[Option<usize>]) -> PackedInt64Array {
    row.iter().map(|p| p.map_or(-1, usize_i64)).collect()
}

fn strings(list: &[String]) -> PackedStringArray {
    list.iter().map(|s| GString::from(s.as_str())).collect()
}

fn vector([x, y]: [u32; 2]) -> Vector2 {
    points(Padding { x, y })
}

fn theme(theme: &Theme) -> VarDictionary {
    vdict! {
        "color" => &named(&theme.colors, |c| color(*c).to_variant()),
        "space" => &named(&theme.spaces, |s| i64::from(*s).to_variant()),
        "type" => &named(&theme.fonts, |f| font(f).to_variant()),
        "frame" => &named(&theme.frames, |layers| {
            layers.iter().map(|l| layer(l).to_variant()).collect::<VarArray>().to_variant()
        }),
        "style" => &named(&theme.styles, |s| style(s).to_variant()),
    }
}

fn named<T>(map: &BTreeMap<String, T>, value: impl Fn(&T) -> Variant) -> VarDictionary {
    let mut out = VarDictionary::new();
    for (name, one) in map {
        out.set(name.as_str(), &value(one));
    }
    out
}

fn color(Rgba([r, g, b, a]): Rgba) -> Color {
    Color::from_rgba8(r, g, b, a)
}

fn font(font: &Font) -> VarDictionary {
    let outline = font.outline;
    vdict! {
        "face" => font.face.name(),
        "size" => i64::from(font.size),
        "tracking" => font.tracking,
        "caps" => font.caps,
        "outline" => outline.map_or(0, |o| i64::from(o.width)),
        "outline_color" => outline.map_or(Color::TRANSPARENT_BLACK, |o| color(o.color)),
    }
}

fn layer(layer: &Layer) -> VarDictionary {
    let mut out = match &layer.paint {
        Paint::Fill {
            color: face,
            color_bottom,
            edge,
            radius,
        } => {
            let mut fill = vdict! { "kind" => "fill", "radius" => i64::from(*radius) };
            if let Some(face) = face {
                fill.set("color", color(*face));
            }
            if let Some(bottom) = color_bottom {
                fill.set("color_bottom", color(*bottom));
            }
            if let Some((edge, width)) = edge {
                fill.set("edge", color(*edge));
                fill.set("width", i64::from(*width));
            }
            fill
        }
        Paint::Shadow {
            color: shade,
            size,
            radius,
        } => vdict! {
            "kind" => "shadow",
            "color" => color(*shade),
            "size" => i64::from(*size),
            "radius" => i64::from(*radius),
        },
        Paint::Image { image, corner } => vdict! {
            "kind" => "image",
            "image" => image.as_str(),
            "corner" => i64::from(*corner),
        },
        Paint::Bar {
            color: line,
            side,
            size,
        } => vdict! {
            "kind" => "bar",
            "color" => color(*line),
            "side" => side.name(),
            "size" => i64::from(*size),
        },
        Paint::Dash {
            color: line,
            dash,
            width,
        } => vdict! {
            "kind" => "dash",
            "color" => color(*line),
            "dash" => i64::from(*dash),
            "width" => i64::from(*width),
        },
    };
    out.set("inset", points(layer.inset));
    out.set("fades", layer.fades);
    out
}

fn style(style: &Style) -> VarDictionary {
    let mut out = vdict! { "plain" => &look(&style.plain) };
    for (state, name) in [
        (State::Hover, "hover"),
        (State::Pressed, "pressed"),
        (State::HoverPressed, "hover_pressed"),
        (State::Disabled, "disabled"),
        (State::Focus, "focus"),
    ] {
        out.set(name, &look(&style.look(state)));
    }
    out
}

fn look(look: &Look) -> VarDictionary {
    let mut out = VarDictionary::new();
    if let Some(font) = &look.font {
        out.set("type", font.as_str());
    }
    if let Some(ink) = look.color {
        out.set("color", color(ink));
    }
    if let Some(frame) = &look.frame {
        out.set("frame", frame.as_str());
    }
    if let Some(padding) = look.padding {
        out.set("padding", points(padding));
    }
    out
}

fn points(Padding { x, y }: Padding) -> Vector2 {
    Vector2i::new(
        i32::try_from(x).unwrap_or(i32::MAX),
        i32::try_from(y).unwrap_or(i32::MAX),
    )
    .to_vector2()
}
