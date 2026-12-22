mod content_library;
mod data_document;
mod edited;
mod game_connection;
mod map_document;
mod name_rules;
mod numeric;
pub mod session;
mod ui_document;
mod ui_files;

use godot::prelude::*;
use shared::branding::DISPLAY_NAME;

struct ClientExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ClientExtension {}

/// Proves the extension loads, and gives the game's name. Reference counted, so asking leaves nothing behind.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct Hello {}

#[godot_api]
impl Hello {
    #[func]
    fn display_name(&self) -> GString {
        DISPLAY_NAME.into()
    }
}
