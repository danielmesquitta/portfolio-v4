//! The address of the missing page, as the terminal on the page prints it.

/// The longest address the terminal prints, in characters. A longer one ends
/// in "…". With 48 characters the error line still fits on one line of the
/// desktop terminal in every language.
const MAX_CHARS: usize = 48;

/// The value of one hexadecimal digit, such as 12 for `c`.
fn hex_value(byte: u8) -> Option<u8> {
    char::from(byte)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

/// Turns each `%XX` back into its byte. `None` when a `%` has no two
/// hexadecimal digits after it, or when the bytes are not UTF-8.
fn percent_decode(path: &str) -> Option<String> {
    let mut decoded = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes.next().and_then(hex_value)?;
            let low = bytes.next().and_then(hex_value)?;
            decoded.push(high * 16 + low);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).ok()
}

/// The path of the missing page, ready to print.
///
/// `path` is `location.pathname`, which the browser percent-encodes: `/caf%C3%A9`
/// prints as `/café`. A path that does not decode prints as it is. Control
/// characters, such as a line break, are left out, so the address stays on its
/// line. An address longer than [`MAX_CHARS`] is cut and ends in "…".
pub(crate) fn typed_path(path: &str) -> String {
    let decoded = percent_decode(path).unwrap_or_else(|| path.to_string());
    let mut chars = decoded.chars().filter(|c| !c.is_control());
    let mut shown: String = chars.by_ref().take(MAX_CHARS).collect();
    if chars.next().is_some() {
        shown.pop();
        shown.push('…');
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_path_prints_as_it_is() {
        assert_eq!(typed_path("/projects"), "/projects");
        assert_eq!(typed_path("/pt/nada"), "/pt/nada");
    }

    #[test]
    fn an_encoded_path_prints_decoded() {
        assert_eq!(typed_path("/caf%C3%A9"), "/café");
        assert_eq!(typed_path("/my%20page"), "/my page");
        assert_eq!(typed_path("/a%2fb"), "/a/b", "lowercase digits decode too");
    }

    #[test]
    fn a_path_that_does_not_decode_prints_as_it_is() {
        assert_eq!(typed_path("/100%"), "/100%", "no digits after the %");
        assert_eq!(typed_path("/50%-off"), "/50%-off", "no hex digits");
        assert_eq!(typed_path("/%+f"), "/%+f", "a sign is not a digit");
        assert_eq!(typed_path("/%FF"), "/%FF", "not UTF-8");
    }

    #[test]
    fn control_characters_are_left_out() {
        assert_eq!(typed_path("/a%0Ab%09c%00"), "/abc");
    }

    #[test]
    fn a_long_path_is_cut_and_ends_in_an_ellipsis() {
        let exact = format!("/{}", "a".repeat(MAX_CHARS - 1));
        assert_eq!(typed_path(&exact), exact, "a path of MAX_CHARS is whole");

        let long = format!("/{}", "a".repeat(MAX_CHARS));
        let shown = typed_path(&long);
        assert_eq!(shown.chars().count(), MAX_CHARS);
        assert!(shown.ends_with('…'), "the cut path was {shown}");
    }

    #[test]
    fn a_long_path_is_cut_between_characters_not_bytes() {
        let long = format!("/{}", "é".repeat(MAX_CHARS));
        assert_eq!(typed_path(&long).chars().count(), MAX_CHARS);
    }
}
