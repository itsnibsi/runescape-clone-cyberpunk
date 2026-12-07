//! Character name rules for the login screen: the same code the server uses (`shared::names`), so the screen can
//! explain a bad name before any server is started.

use godot::prelude::*;
use shared::names::validate_name;

#[derive(GodotClass)]
#[class(base = RefCounted, init)]
pub struct NameRules {
    base: Base<RefCounted>,
}

#[godot_api]
impl NameRules {
    /// An explanation of what is wrong with `name`, or an empty string if it is acceptable.
    #[func]
    fn problem(&self, name: GString) -> GString {
        match validate_name(&name.to_string()) {
            Ok(_) => GString::new(),
            Err(e) => GString::from(e.to_string().as_str()),
        }
    }

    /// The name as the server will store it (trimmed, spaces collapsed), or an empty string if invalid.
    #[func]
    fn normalized(&self, name: GString) -> GString {
        validate_name(&name.to_string())
            .map_or_else(|_| GString::new(), |n| GString::from(n.as_str()))
    }
}
