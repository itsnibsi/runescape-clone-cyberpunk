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

/// For everybody on a server others can join.
pub const HELP_REALM: &[&str] =
    &["/report <name> <what>: tell the moderators. Their last lines go with it."];
/// For moderators and operators.
pub const HELP_MODERATOR: &[&str] = &[
    "/eject <name> <why>: put somebody off the server. /mute <name> <time> <why>, /unmute <name>.",
    "/look <name>: rank, last sign-in and record. /reports, /close <number>.",
    "A time is like 10m, 2h or 3d. A name with spaces may need quotes.",
];
/// For operators only.
pub const HELP_OPERATOR: &[&str] = &[
    "/ban <name> <time|forever> <why>, /unban <name>.",
    "/announce <text>: to everyone. /save: write everyone now.",
];

/// The longest name at the start of `text` that `known` (given the canonical name) has heard of, and what follows it.
pub fn longest_name(text: &str, mut known: impl FnMut(&str) -> bool) -> Option<(&str, &str)> {
    let ends = text
        .char_indices()
        .filter(|(_, c)| *c == ' ')
        .map(|(i, _)| i)
        .chain([text.len()])
        // Stray spaces and hyphens do not count, but nobody types many.
        .take_while(|&end| end <= crate::names::NAME_MAX_LEN * 2);
    ends.filter(|&end| known(&crate::names::canonical_key(&text[..end])))
        .last()
        .map(|end| (&text[..end], text[end..].trim()))
}

/// The longest a mute or a ban with a number can be (a year); longer is `forever`.
pub const SPAN_MOST_SECONDS: u64 = 365 * 24 * 60 * 60;

/// How long a mute or a ban is to last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Seconds(u64),
    Forever,
}

/// `10m`, `2h`, `3d` or `forever`. `None` for nothing, zero, nonsense and anything over a year.
pub fn parse_span(word: &str) -> Option<Span> {
    if word.eq_ignore_ascii_case("forever") {
        return Some(Span::Forever);
    }
    let unit = match word.chars().last()?.to_ascii_lowercase() {
        'm' => 60,
        'h' => 60 * 60,
        'd' => 24 * 60 * 60,
        _ => return None,
    };
    let digits = &word[..word.len() - 1];
    // `parse` alone would take a sign.
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds = digits.parse::<u64>().ok()?.checked_mul(unit)?;
    (1..=SPAN_MOST_SECONDS)
        .contains(&seconds)
        .then_some(Span::Seconds(seconds))
}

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
    /// A name, then what happened.
    Report(&'a str),
    /// A name, then why.
    Eject(&'a str),
    /// A name, a time, then why.
    Mute(&'a str),
    Unmute(&'a str),
    /// A name, a time, then why.
    Ban(&'a str),
    Unban(&'a str),
    Announce(&'a str),
    Look(&'a str),
    Reports,
    /// A report's number.
    Close(&'a str),
    Save,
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
        "report" => Command::Report(rest),
        "eject" => Command::Eject(rest),
        "mute" => Command::Mute(rest),
        "unmute" => Command::Unmute(rest),
        "ban" => Command::Ban(rest),
        "unban" => Command::Unban(rest),
        "announce" => Command::Announce(rest),
        "look" => Command::Look(rest),
        "reports" => Command::Reports,
        "close" => Command::Close(rest),
        "save" => Command::Save,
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

    #[test]
    fn a_time_is_a_number_and_a_unit_up_to_a_year() {
        assert_eq!(parse_span("10m"), Some(Span::Seconds(600)));
        assert_eq!(parse_span("2H"), Some(Span::Seconds(7200)));
        assert_eq!(parse_span("365d"), Some(Span::Seconds(SPAN_MOST_SECONDS)));
        assert_eq!(parse_span("forever"), Some(Span::Forever));
        for bad in [
            "",
            "m",
            "0m",
            "10",
            "-1m",
            "+1m",
            "1h30m",
            "366d",
            "10s",
            "1é",
            "é",
            "99999999999999999999d",
        ] {
            assert_eq!(parse_span(bad), None, "{bad:?}");
        }
    }
}
