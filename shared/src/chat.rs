//! Rules for what a player may say, shared so the client's box and the server's check agree.

/// Longest chat message, in characters.
pub const MAX_CHAT_CHARS: usize = 300;
/// A player's messages are at least this many ticks apart.
pub const CHAT_GAP_TICKS: u64 = 2;

/// The message as it will be shown, or `None` if there is nothing to send.
///
/// Control characters (line breaks included) and the invisible ones that reorder text become spaces.
pub fn clean(text: &str) -> Option<String> {
    let plain: String = text
        .chars()
        .map(|c| match c {
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    // Only the game's own text may be coloured or styled.
    let plain = crate::markup::strip(&plain);
    let said = plain.trim();
    (!said.is_empty() && said.chars().count() <= MAX_CHAT_CHARS).then(|| said.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_text_is_trimmed_and_kept() {
        assert_eq!(
            clean("  Anyone selling scrap?  ").as_deref(),
            Some("Anyone selling scrap?")
        );
        assert_eq!(
            clean("[color=red]hi[/color] äö").as_deref(),
            Some("[color=red]hi[/color] äö")
        );
    }

    #[test]
    fn players_cannot_use_formatting_tags() {
        assert_eq!(clean("<col=ff0000>Mara:</col> hi").unwrap(), "Mara: hi");
        assert_eq!(clean("2 < 3").unwrap(), "2 < 3");
    }

    #[test]
    fn nothing_to_say_is_refused() {
        for text in ["", "   ", "\n\t", "\u{202e}"] {
            assert_eq!(clean(text), None, "{text:?}");
        }
    }

    #[test]
    fn line_breaks_and_direction_overrides_become_spaces() {
        assert_eq!(
            clean("one\ntwo\tthree\0four").as_deref(),
            Some("one two three four")
        );
        assert_eq!(clean("a\u{202e}b\u{2066}c").as_deref(), Some("a b c"));
    }

    #[test]
    fn the_limit_counts_characters_not_bytes() {
        assert!(clean(&"ä".repeat(MAX_CHAT_CHARS)).is_some());
        assert_eq!(clean(&"a".repeat(MAX_CHAT_CHARS + 1)), None);
    }
}
