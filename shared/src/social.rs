//! What is typed after a `/`: talking to people who are not beside you, and going about together. Parsed on the server;
//! the client only sends the line.

/// Most people in a party.
pub const PARTY_MAX: usize = 5;
/// An invitation is good for this many ticks (a minute).
pub const INVITE_TICKS: u64 = 600;
/// One person's lines to everyone are at least this many ticks apart (five seconds).
pub const WORLD_GAP_TICKS: u64 = 50;
/// Most names one character can ignore.
pub const IGNORED_MAX: usize = 200;
/// Most names `/who` lists.
pub const WHO_MAX: usize = 50;

/// One line each, for `/help`.
pub const HELP: &[&str] = &[
    "/w <name> <text>: whisper. /r <text>: answer the last whisper.",
    "/world <text>: say it to everyone online.",
    "/invite <name>, /accept, /decline: make a party. /p <text>: talk to it.",
    "/party: who is in it. /leave: leave it. /kick <name>: for its leader.",
    "/who: who is online. /ignore <name>, /unignore <name>: stop or start hearing somebody.",
];

/// A slash command; names are still as typed, joined to what follows them, since a name may have spaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Help,
    /// A name, then what to say.
    Whisper(&'a str),
    Reply(&'a str),
    World(&'a str),
    PartySay(&'a str),
    Invite(&'a str),
    Accept,
    Decline,
    Leave,
    Kick(&'a str),
    Party,
    Who,
    /// With no name: list them.
    Ignore(&'a str),
    Unignore(&'a str),
}

/// Read a line that starts with `/`. `None` if there is no such command.
pub fn parse(line: &str) -> Option<Command<'_>> {
    let line = line.trim().strip_prefix('/')?;
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    let rest = rest.trim();
    Some(match word.to_ascii_lowercase().as_str() {
        "help" | "?" => Command::Help,
        "w" | "whisper" | "tell" => Command::Whisper(rest),
        "r" | "reply" => Command::Reply(rest),
        "world" | "g" => Command::World(rest),
        "p" => Command::PartySay(rest),
        "invite" => Command::Invite(rest),
        "accept" => Command::Accept,
        "decline" => Command::Decline,
        "leave" => Command::Leave,
        "kick" => Command::Kick(rest),
        "party" => Command::Party,
        "who" => Command::Who,
        "ignore" => Command::Ignore(rest),
        "unignore" => Command::Unignore(rest),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_read_with_what_follows() {
        assert_eq!(
            parse("/w Mara Voss  hi "),
            Some(Command::Whisper("Mara Voss  hi"))
        );
        assert_eq!(parse("/WHO"), Some(Command::Who));
        assert_eq!(parse("/p"), Some(Command::PartySay("")));
        assert_eq!(parse("/dance"), None);
        assert_eq!(parse("/"), None);
        assert_eq!(parse("hello"), None);
    }
}
