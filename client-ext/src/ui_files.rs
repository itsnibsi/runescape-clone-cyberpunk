//! `content/ui` for GDScript: read and checked by `shared::ui`, handed over with every name replaced by what it stands
//! for, so that the client only draws.

use godot::prelude::*;
use shared::content::load_defs;
use shared::ui::{
    Color as Rgba, Face, Font, Layer, Look, Padding, Paint, Side, State, Style, Theme, Ui, load_ui,
};
use std::path::Path;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted)]
pub struct UiFiles {
    base: Base<RefCounted>,
    ui: Ui,
    last_error: String,
}

#[godot_api]
impl UiFiles {
    /// Read every interface file under the content directory `path`. `false` and `last_error()` if any is broken; what
    /// was read before stays.
    #[func]
    fn load(&mut self, path: GString) -> bool {
        self.last_error.clear();
        let root = path.to_string();
        let root = Path::new(&root);
        let read = load_defs(root).and_then(|defs| load_ui(root, &defs.containers));
        match read {
            Ok(ui) => self.ui = ui,
            Err(errors) => {
                let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
                self.last_error = lines.join("\n");
            }
        }
        self.last_error.is_empty()
    }

    #[func]
    fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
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

fn named<T>(
    map: &std::collections::BTreeMap<String, T>,
    value: impl Fn(&T) -> Variant,
) -> VarDictionary {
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
    let face = match font.face {
        Face::Inter => "inter",
        Face::BarlowCondensedSemibold => "barlow_condensed_semibold",
        Face::PlexMono => "plex_mono",
    };
    let outline = font.outline;
    vdict! {
        "face" => face,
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
            "side" => match side {
                Side::Top => "top",
                Side::Bottom => "bottom",
                Side::Left => "left",
                Side::Right => "right",
            },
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
