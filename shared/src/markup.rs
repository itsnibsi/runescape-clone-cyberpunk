//! Text formatting for everything the game shows: `<col=ff0000>red</col>`, `<b>bold</b>`, `<i>italic</i>`.
//! Tags nest and unclosed ones end with the text. Anything else that looks like a tag is plain text.
//! Content and scripts may use them; what a player types is stripped (`strip`) so no one can dress up their chat as
//! the game's own words. The client has the same parser in `scripts/markup.gd`; `tests/markup_cases.txt`-style cases
//! below are mirrored in the smoke test.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Span {
    pub text: String,
    /// 0xRRGGBB.
    pub color: Option<u32>,
    pub bold: bool,
    pub italic: bool,
}

enum Tag {
    Col(u32),
    Bold,
    Italic,
    EndCol,
    EndBold,
    EndItalic,
}

/// The tag at the start of `s` (which begins with `<`) and its length in bytes.
fn tag(s: &str) -> Option<(Tag, usize)> {
    let end = s.find('>')?;
    let body = &s[1..end];
    let t = match body {
        "b" => Tag::Bold,
        "i" => Tag::Italic,
        "/b" => Tag::EndBold,
        "/i" => Tag::EndItalic,
        "/col" => Tag::EndCol,
        _ => {
            let hex = body.strip_prefix("col=")?;
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            Tag::Col(u32::from_str_radix(hex, 16).ok()?)
        }
    };
    Some((t, end + 1))
}

/// The text cut into runs of one style.
pub fn parse(text: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut cols: Vec<u32> = Vec::new();
    let (mut bold, mut italic) = (0u32, 0u32);
    let mut run = String::new();
    let mut rest = text;
    let flush = |run: &mut String, spans: &mut Vec<Span>, cols: &[u32], bold: u32, italic: u32| {
        if !run.is_empty() {
            spans.push(Span {
                text: std::mem::take(run),
                color: cols.last().copied(),
                bold: bold > 0,
                italic: italic > 0,
            });
        }
    };
    while let Some(i) = rest.find('<') {
        run.push_str(&rest[..i]);
        rest = &rest[i..];
        match tag(rest) {
            Some((t, len)) => {
                flush(&mut run, &mut spans, &cols, bold, italic);
                match t {
                    Tag::Col(c) => cols.push(c),
                    Tag::EndCol => {
                        cols.pop();
                    }
                    Tag::Bold => bold += 1,
                    Tag::EndBold => bold = bold.saturating_sub(1),
                    Tag::Italic => italic += 1,
                    Tag::EndItalic => italic = italic.saturating_sub(1),
                }
                rest = &rest[len..];
            }
            None => {
                run.push('<');
                rest = &rest[1..];
            }
        }
    }
    run.push_str(rest);
    flush(&mut run, &mut spans, &cols, bold, italic);
    spans
}

/// The words with every tag removed.
pub fn strip(text: &str) -> String {
    parse(text).into_iter().map(|s| s.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_one_span() {
        assert_eq!(parse("a < b > c").len(), 1);
        assert_eq!(strip("a < b > c"), "a < b > c");
    }

    #[test]
    fn colour_bold_and_italic_apply_until_closed() {
        let s = parse("one <col=ff0000>two <b>three</b></col> four");
        let words: Vec<_> = s.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(words, ["one ", "two ", "three", " four"]);
        assert_eq!(s[1].color, Some(0xff0000));
        assert!(s[2].bold && s[2].color == Some(0xff0000));
        assert_eq!(s[3].color, None);
    }

    #[test]
    fn colours_nest() {
        let s = parse("<col=ff0000>a<col=00ff00>b</col>c</col>");
        let colours: Vec<_> = s.iter().map(|s| s.color).collect();
        assert_eq!(colours, [Some(0xff0000), Some(0x00ff00), Some(0xff0000)]);
    }

    #[test]
    fn unknown_and_broken_tags_stay_as_text() {
        assert_eq!(strip("<col=zzzzzz>x</col>"), "<col=zzzzzz>x");
        assert_eq!(strip("<script>x</script>"), "<script>x</script>");
        assert_eq!(strip("<col=ff00>x"), "<col=ff00>x");
    }

    #[test]
    fn unclosed_tags_end_with_the_text_and_stray_closers_are_harmless() {
        let s = parse("<i>slanted");
        assert!(s[0].italic);
        assert_eq!(strip("</b></col>x"), "x");
    }
}
