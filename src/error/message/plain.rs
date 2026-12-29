//! Plain wording for the raw messages of the OS and the YAML parser.
use std::io;

/// The I/O failure in plain words, without the `(os error N)` suffix.
pub(super) fn plain_io(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(_) => io::Error::from(e.kind()).to_string(),
        None => e.to_string(),
    }
}

/// The parser message without Rust type names.
pub(super) fn plain_parse(message: &str) -> String {
    message
        .replace(
            "expected struct Config",
            "expected `rules` and `exclude` keys",
        )
        .replace(
            "expected struct Rule",
            "expected a rule with a `pattern` key",
        )
        .replace("expected usize", "expected a whole number")
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_the_message_of_an_error_without_an_os_code() {
        let e = std::io::Error::other("not valid UTF-8");
        assert_eq!(super::plain_io(&e), "not valid UTF-8");
    }
}
