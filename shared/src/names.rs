//! Character name rules, shared by the client (early feedback) and the server (the authority).
//!
//! A display name is trimmed, has runs of spaces collapsed to one, and must be 3-16 characters of ASCII letters,
//! digits, space, underscore and hyphen, with at least one letter. Anything else (control characters, combining
//! marks, non-ASCII look-alikes, SQL-looking punctuation) is rejected rather than stripped.
//! [`canonical_key`] is the uniqueness key: names that differ only by case, spaces, underscores or hyphens collide.

pub const NAME_MIN_LEN: usize = 3;
pub const NAME_MAX_LEN: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("name must be at least {NAME_MIN_LEN} characters")]
    TooShort,
    #[error("name must be at most {NAME_MAX_LEN} characters")]
    TooLong,
    #[error("name may only contain letters, digits, spaces, underscores and hyphens")]
    InvalidCharacter,
    #[error("name must contain at least one letter")]
    NoLetter,
}

/// Check `raw` and return the normalized display name.
pub fn validate_name(raw: &str) -> Result<String, NameError> {
    let mut name = String::with_capacity(raw.len().min(64));
    for word in raw.split(' ').filter(|w| !w.is_empty()) {
        if !word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(NameError::InvalidCharacter);
        }
        if !name.is_empty() {
            name.push(' ');
        }
        name.push_str(word);
    }
    // Invalid characters win over length so a 1 MiB blob of emoji reports what is wrong with it, cheaply.
    let len = name.len(); // ASCII only here, so bytes == characters
    if len < NAME_MIN_LEN {
        return Err(NameError::TooShort);
    }
    if len > NAME_MAX_LEN {
        return Err(NameError::TooLong);
    }
    if !name.chars().any(|c| c.is_ascii_alphabetic()) {
        return Err(NameError::NoLetter);
    }
    Ok(name)
}

/// Uniqueness key of an already validated name: lowercase with spaces, underscores and hyphens removed.
pub fn canonical_key(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-'))
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ordinary_names() {
        assert_eq!(validate_name("Bob").unwrap(), "Bob");
        assert_eq!(validate_name("Mara Voss").unwrap(), "Mara Voss");
        assert_eq!(validate_name("a_b-c1").unwrap(), "a_b-c1");
        assert_eq!(
            validate_name("x".repeat(NAME_MAX_LEN).as_str())
                .unwrap()
                .len(),
            16
        );
    }

    #[test]
    fn trims_and_collapses_spaces() {
        assert_eq!(validate_name("  Mara   Voss  ").unwrap(), "Mara Voss");
    }

    #[test]
    fn rejects_bad_lengths() {
        assert_eq!(validate_name(""), Err(NameError::TooShort));
        assert_eq!(validate_name("   "), Err(NameError::TooShort));
        assert_eq!(validate_name("ab"), Err(NameError::TooShort));
        assert_eq!(validate_name(&"x".repeat(17)), Err(NameError::TooLong));
        // Length is measured after normalization, so padding does not make a short name valid or a valid one too long.
        assert_eq!(validate_name("  ab  "), Err(NameError::TooShort));
        assert!(validate_name(&format!("  {}  ", "x".repeat(16))).is_ok());
    }

    #[test]
    fn rejects_names_without_a_letter() {
        assert_eq!(validate_name("12345"), Err(NameError::NoLetter));
        assert_eq!(validate_name("_-_"), Err(NameError::NoLetter));
    }

    #[test]
    fn rejects_unsafe_and_non_ascii_characters() {
        for bad in [
            "bo\u{0301}b",
            "Bob\n",
            "Bob\t",
            "Bob\0",
            "a'; DROP",
            "Ünï",
            "Bob😀",
            "Bob\u{a0}Smith",
            "<b>Bob</b>",
            "Bob.Smith",
        ] {
            assert_eq!(
                validate_name(bad),
                Err(NameError::InvalidCharacter),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn huge_input_is_rejected_without_trouble() {
        assert!(validate_name(&"😀".repeat(1_000_000)).is_err());
        assert!(validate_name(&"a ".repeat(1_000_000)).is_err());
    }

    #[test]
    fn canonical_key_collapses_case_spaces_underscores_and_hyphens() {
        assert_eq!(canonical_key("Bob Smith"), canonical_key("BOB_smith"));
        assert_eq!(canonical_key("Bob-Smith"), "bobsmith");
        assert_ne!(canonical_key("Bob"), canonical_key("Bobs"));
    }

    #[test]
    fn every_valid_name_has_a_non_empty_key() {
        for name in ["a__", "-a-", " a b "] {
            if let Ok(n) = validate_name(name) {
                assert!(!canonical_key(&n).is_empty());
            }
        }
        assert!(!canonical_key(&validate_name("a_-").unwrap_or_else(|_| "abc".into())).is_empty());
    }
}
