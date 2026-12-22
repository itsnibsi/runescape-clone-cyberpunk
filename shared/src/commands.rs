//! The developer chat commands a dev server answers to, listed once for the help window.

/// `(name, arguments, what it does)`. The server handles each in `World::command`.
pub const COMMANDS: [(&str, &str, &str); 39] = [
    (
        "::tele",
        "<anchor|mark> | <x> <y> [level]",
        "Jump to a named place (an alias such as junction, or an anchor such as junction.bank), a bookmark or a tile. Level -1 is below ground, 1 upstairs; left out, you stay on yours.",
    ),
    (
        "::jump",
        "<anchor|mark> | <x> <y> [level] [in=<ticks>]",
        "Like ::tele, but announced a beat ahead (or in=<ticks>) the way a clinic return or a metro will be: the client builds the place and plays a departure first. Walking calls it off.",
    ),
    (
        "::arrive",
        "",
        "Ride in on the cart again, the way a new character first enters the game.",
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
        "<skill|all> <level>",
        "Set a skill, or all of them, from 1 to 99: salvaging, fishing, attack, constitution...",
    ),
    (
        "::xp",
        "<skill> <amount>",
        "Get XP in a skill the real way, level-ups and all.",
    ),
    (
        "::find",
        "<word>",
        "Search the names commands take: items, creatures, vars and places.",
    ),
    (
        "::reset",
        "skills | items | quests | all",
        "Put skills back to the start, empty everything you own, set every quest var back, or all of it as a new character at home. ::load undo takes it back.",
    ),
    (
        "::save",
        "<name>",
        "Keep your whole character as it is now, position included, as a savestate.",
    ),
    (
        "::load",
        "<name>",
        "Become a savestate again. ::load undo is you from before the last ::load or ::reset.",
    ),
    ("::saves", "", "List your savestates."),
    (
        "::god",
        "",
        "Turn taking no damage on or off, until you log out.",
    ),
    (
        "::kill",
        "",
        "What you are fighting dies the ordinary way: XP, drops and a respawn.",
    ),
    (
        "::drops",
        "<creature> [kills]",
        "Roll a creature's drop table for 1000 kills (or as many as you say) and see the rates. Nothing is made.",
    ),
    (
        "::goto",
        "<name>|<x> <y> [level]",
        "Stand beside the nearest creature or person of that name, or as near that tile as can be: ::goto mara, ::goto 17 19.",
    ),
    ("::bank", "", "Open your bank wherever you are."),
    ("::stops", "", "Know every Line stop, to try the trams."),
    (
        "::respawn",
        "",
        "Dead creatures and picked up ground items come back now.",
    ),
    (
        "::speed",
        "<1-20>",
        "Run the game that many times faster, until you log out. ::speed 1 is normal.",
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
    (
        "::reload",
        "[maps]",
        "Reload the server's scripts, or the maps and zones.",
    ),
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
        "::mark",
        "<name>",
        "Save where you stand as a bookmark (lowercase, up to 24 characters). ::tele <name> comes back; a mark wins over a built-in place of the same name (that stays ::tele place:<name>).",
    ),
    ("::marks", "", "List your bookmarks."),
    ("::unmark", "<name>", "Remove a bookmark."),
    (
        "::hit",
        "<hit|miss|guarded|sure|overtime> [n]",
        "Show a splat of that kind on your target, or on you. No damage is done.",
    ),
    (
        "::hurt",
        "<n>",
        "Lose n health, but never the last point (::die for that).",
    ),
    ("::heal", "<n|full>", "Gain n health, or all of it."),
    (
        "::effect",
        "<bleeding|stunned|guarding> [seconds]",
        "Show an effect on your target, or on you. Only shown: nothing is applied.",
    ),
    (
        "::clear",
        "",
        "Remove what ::spawn made (same as ::spawn clear).",
    ),
    (
        "::help",
        "[word]",
        "List these commands, or the ones that mention the word.",
    ),
    (
        "::die",
        "",
        "Be knocked out where you stand, to try the recovery cache.",
    ),
];
