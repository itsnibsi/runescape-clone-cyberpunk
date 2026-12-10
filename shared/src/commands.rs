//! The developer chat commands a dev server answers to, listed once for the help window.

/// `(name, arguments, what it does)`. The server handles each in `World::command`.
pub const COMMANDS: [(&str, &str, &str); 6] = [
    (
        "::tele",
        "<x> <y> [level]",
        "Jump to a tile. Level -1 is below ground, 1 upstairs; left out, you stay on yours.",
    ),
    ("::home", "", "Jump back to where a new character starts."),
    (
        "::item",
        "<name> [count]",
        "Get an item: scrip, pry_bar, hand_line, plank, scrap_steel...",
    ),
    (
        "::setlevel",
        "<skill> <level>",
        "Set a skill from 1 to 99: salvaging, fishing, attack, constitution...",
    ),
    (
        "::var",
        "<name> [value]",
        "Read or set quest state: ::var crossing 0 or ::var mara_errand 0 starts one over.",
    ),
    ("::reload", "", "Reload the server's scripts."),
];
