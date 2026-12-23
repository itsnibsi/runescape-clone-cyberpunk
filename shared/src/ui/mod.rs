//! The interface as data (`content/ui`, `docs/design/ui-format.md`, ADR 0033): windows and themes that any client can
//! draw. The files hold layout, looks, data names and intents, all from the closed lists here. Nothing is computed.

mod edit;
mod load;
mod menu;
mod names;
mod raw;
mod theme;
mod window;

#[cfg(test)]
mod edit_tests;
#[cfg(test)]
mod tests;

pub use edit::{
    UiDocument, data_for, intents_for, node_keys, node_types, usual_style, window_keys,
};
pub use load::{UI_DIR, load_ui, load_ui_texts, read_ui_texts};
pub use menu::{Args, Asked, Does, Offer, resolve_menu};
pub use names::{
    Action, Align, Condition, Data, Event, Extra, Face, Icon, Intent, Picture, Placement, Role,
    Side, Sort,
};
pub use raw::Length;
pub use theme::{
    BASE, COLORS, Color, Font, Layer, Look, Outline, Padding, Paint, SPACES, STYLES, State, Style,
    Theme,
};
pub use window::{
    Across, Choice, Choosing, Entry, Node, Place, Press, Size, Slots, Widget, Window,
};

use std::collections::BTreeMap;

/// Every window and theme. Equal when they say the same, whatever order or file they were written in.
#[derive(Clone, Debug, Default)]
pub struct Ui {
    pub windows: BTreeMap<String, Window>,
    pub themes: BTreeMap<String, Theme>,
    /// The file each is in, by `window.<id>` or `theme.<id>`, relative to the content directory.
    pub files: BTreeMap<String, String>,
}

impl PartialEq for Ui {
    fn eq(&self, other: &Ui) -> bool {
        self.windows == other.windows && self.themes == other.themes
    }
}

/// The JSON Schema of a file under `content/ui`.
#[cfg(feature = "schema")]
pub fn schema() -> schemars::Schema {
    let settings = schemars::generate::SchemaSettings::draft07();
    settings
        .into_generator()
        .into_root_schema_for::<raw::RawFile>()
}
