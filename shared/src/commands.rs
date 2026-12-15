//! The developer chat commands a dev server answers to, listed once for the help window.

/// `(name, arguments, what it does)`. The server handles each in `World::command`.
pub const COMMANDS: [(&str, &str, &str); 14] = [
    (
        "::tele",
        "<place> | <x> <y> [level]",
        "Jump to a place or a tile. Level -1 is below ground, 1 upstairs; left out, you stay on yours.",
    ),
    ("::home", "", "Jump back to where a new character starts."),
    (
        "::run",
        "",
        "Turn endless run energy on or off, until you log out.",
    ),
    (
        "::snap",
        "",
        "Turn instant move on or off: a click puts you on the tile with no walking, until you log out.",
    ),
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
        "::adrenaline",
        "<0-100>",
        "Set your adrenaline, to try the abilities that spend it.",
    ),
    (
        "::var",
        "<name> [value]",
        "Read or set quest state: ::var crossing 0 or ::var mara_errand 0 starts one over.",
    ),
    ("::reload", "", "Reload the server's scripts."),
    (
        "::spawn",
        "<npc> [count] | clear",
        "Make creatures beside you: feral_dog, slag_rat... They do not come back; clear removes them.",
    ),
    (
        "::tick",
        "pause | step [ticks] | resume",
        "Hold the server's ticks and run them by hand. A beat is 6 ticks.",
    ),
    (
        "::inspect",
        "[x y] | npc <id> | player <id> | item <id>",
        "What is on a tile (yours if none): collision, who stands there, the objects that cover it. Or what the server knows of one creature, player or item on the ground.",
    ),
    (
        "::trace",
        "capture [name] | stages",
        "capture: save everything this server was given since it started to repro/<name>.json (`studio replay` runs it again). stages: where the tick's time went since you last asked.",
    ),
    (
        "::die",
        "",
        "Be knocked out where you stand, to try the recovery cache.",
    ),
];

/// Places `::tele` knows by name, for testing: `(name, x, y, level)`.
pub const PLACES: [(&str, i32, i32, i16); 11] = [
    ("junction", 32, 32, 0),
    ("hill", 28, 73, 0),
    ("pit", 6, 36, 0),
    ("salvage", 20, 17, 0),
    ("canal", 40, 13, 0),
    ("dog", 56, 53, 0),
    ("cokeworks", 280, 45, 0),
    ("highway", 345, 30, 0),
    ("acres", 473, 22, 0),
    ("railyard", 207, 52, -1),
    // The test arena: a flat, empty square far from the world (`client/tools/make_arena.gd`).
    ("arena", 32, 544, 0),
];
