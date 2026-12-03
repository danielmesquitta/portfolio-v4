//! The address of the LinkedIn search for Daniel's posts.

use std::fmt::Write as _;

use crate::logic::data::{LINKEDIN_MEMBER_ID, LINKEDIN_SEARCH_URL};

/// The `origin` value LinkedIn puts in the address of a filtered search.
pub(crate) const SEARCH_ORIGIN: &str = "FACETED_SEARCH";

/// The `fromMember` value: a JSON list with Daniel's member id.
pub(crate) fn from_member() -> String {
    format!(r#"["{LINKEDIN_MEMBER_ID}"]"#)
}

/// Writes every byte as `%XX`, except letters, digits, and `-`, `_`, `.`,
/// `~`. A space becomes `%20`, the form LinkedIn writes itself.
fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// The LinkedIn address that lists Daniel's posts about `query`.
pub(crate) fn linkedin_search_url(query: &str) -> String {
    format!(
        "{LINKEDIN_SEARCH_URL}?keywords={}&origin={SEARCH_ORIGIN}&fromMember={}",
        percent_encode(query.trim()),
        percent_encode(&from_member()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_opens_linkedin_with_only_daniels_posts() {
        assert_eq!(
            linkedin_search_url("rate limiting"),
            "https://www.linkedin.com/search/results/content/?keywords=rate%20limiting&origin=FACETED_SEARCH&fromMember=%5B%22ACoAAC8LPFIBVgunf77t7edV6htZvpGL11bjvE8%22%5D"
        );
    }

    #[test]
    fn a_search_drops_the_spaces_around_the_words() {
        assert_eq!(
            linkedin_search_url("  go  "),
            linkedin_search_url("go"),
            "spaces around the words changed the address"
        );
    }

    #[test]
    fn a_search_encodes_symbols_and_accents() {
        // `&`, `+`, and `#` would otherwise end or change the `keywords` value.
        assert_eq!(percent_encode("a&b+c#d"), "a%26b%2Bc%23d");
        assert_eq!(percent_encode("migração"), "migra%C3%A7%C3%A3o");
        assert_eq!(percent_encode("go-1.22_x~"), "go-1.22_x~");
    }
}
