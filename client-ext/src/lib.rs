mod content_library;
mod game_connection;
mod name_rules;
pub mod session;

use godot::prelude::*;
use shared::branding::DISPLAY_NAME;

struct ClientExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ClientExtension {}

/// Smoke-test node proving the extension loads.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct Hello {
    base: Base<Node>,
}

#[godot_api]
impl INode for Hello {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl Hello {
    #[func]
    fn display_name(&self) -> GString {
        DISPLAY_NAME.into()
    }
}
