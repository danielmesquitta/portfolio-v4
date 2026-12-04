//! Splits a headline into its lines.

/// Splits a headline at the line breaks in its translation.
pub(crate) fn split_lines(text: &str) -> Vec<&str> {
    text.split('\n').collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_headline_splits_at_its_line_breaks() {
        assert_eq!(
            split_lines("I make slow\nservices fast."),
            ["I make slow", "services fast."]
        );
    }

    #[test]
    fn a_headline_without_a_break_is_one_line() {
        assert_eq!(split_lines("Write to me."), ["Write to me."]);
    }
}
