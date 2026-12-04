//! Finds the off-topic marker at the start of an answer.

/// The word the model answers, alone, for a question that is not about Daniel.
/// The visitor gets a fixed sentence instead (see [`MarkerFilter`]).
pub const OFF_TOPIC_MARKER: &str = "OFF_TOPIC";

/// What the filter lets through for one piece of the answer.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Passed {
    /// Text of a normal answer.
    Text(String),
    /// The answer is the off-topic marker. Show the fixed sentence instead.
    OffTopic,
}

/// Finds the off-topic marker at the start of an answer.
///
/// The answer arrives in pieces, so the filter holds the first characters back
/// while they can still be the start of the marker. The marker is short, so
/// the visitor does not notice the wait.
#[derive(Debug)]
pub(crate) enum MarkerFilter {
    /// The text so far can still become the marker.
    Holding(String),
    /// A normal answer. Every piece passes.
    Passing,
    /// The answer started with the marker. Nothing more passes.
    Blocked,
}

impl MarkerFilter {
    pub(crate) fn new() -> Self {
        Self::Holding(String::new())
    }

    pub(crate) fn push(&mut self, piece: &str) -> Option<Passed> {
        match self {
            Self::Passing => Some(Passed::Text(piece.to_owned())),
            Self::Blocked => None,
            Self::Holding(held) => {
                held.push_str(piece);
                let start = strip_wrapping(held);
                if start.starts_with(OFF_TOPIC_MARKER) {
                    *self = Self::Blocked;
                    Some(Passed::OffTopic)
                } else if OFF_TOPIC_MARKER.starts_with(start) {
                    None
                } else {
                    let text = std::mem::take(held);
                    *self = Self::Passing;
                    Some(Passed::Text(text))
                }
            }
        }
    }

    /// The answer ended. Returns the text that was still held back.
    pub(crate) fn finish(&mut self) -> Option<Passed> {
        match std::mem::replace(self, Self::Passing) {
            Self::Holding(held) if !held.trim().is_empty() => Some(Passed::Text(held)),
            Self::Holding(_) | Self::Passing | Self::Blocked => None,
        }
    }
}

/// Skips spaces and the quote marks a model sometimes puts around a keyword.
fn strip_wrapping(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '`' | '"' | '\'' | '*'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feeds the pieces to a new filter and returns everything that passed.
    fn filter(pieces: &[&str]) -> Vec<Passed> {
        let mut filter = MarkerFilter::new();
        let mut passed: Vec<Passed> = pieces
            .iter()
            .filter_map(|piece| filter.push(piece))
            .collect();
        passed.extend(filter.finish());
        passed
    }

    fn text(text: &str) -> Passed {
        Passed::Text(text.to_owned())
    }

    #[test]
    fn a_normal_answer_passes_unchanged() {
        assert_eq!(
            filter(&["He ", "uses ", "Go."]),
            [text("He "), text("uses "), text("Go.")]
        );
    }

    #[test]
    fn the_marker_alone_becomes_off_topic() {
        assert_eq!(filter(&["OFF_TOPIC"]), [Passed::OffTopic]);
    }

    #[test]
    fn the_marker_in_pieces_becomes_off_topic() {
        assert_eq!(filter(&["OFF", "_TOP", "IC"]), [Passed::OffTopic]);
    }

    #[test]
    fn text_after_the_marker_is_dropped() {
        assert_eq!(
            filter(&["OFF_TOPIC", ". But here is a poem:", " roses"]),
            [Passed::OffTopic]
        );
    }

    #[test]
    fn spaces_and_quote_marks_around_the_marker_are_ignored() {
        assert_eq!(filter(&["\n `OFF_", "TOPIC`"]), [Passed::OffTopic]);
        assert_eq!(filter(&["\"OFF_TOPIC\""]), [Passed::OffTopic]);
    }

    #[test]
    fn an_answer_that_only_starts_like_the_marker_passes_whole() {
        assert_eq!(
            filter(&["OFF", "ICE hours are not in the sources."]),
            [text("OFFICE hours are not in the sources.")]
        );
        assert_eq!(filter(&["O", "n LinkedIn."]), [text("On LinkedIn.")]);
    }

    #[test]
    fn an_answer_that_ends_inside_the_marker_passes() {
        assert_eq!(filter(&["OFF_"]), [text("OFF_")]);
    }

    #[test]
    fn an_empty_answer_passes_nothing() {
        assert_eq!(filter(&[]), []);
        assert_eq!(filter(&["  ", "\n"]), []);
    }

    #[test]
    fn the_marker_in_the_middle_of_an_answer_is_plain_text() {
        assert_eq!(
            filter(&["He said ", "OFF_TOPIC"]),
            [text("He said "), text("OFF_TOPIC")]
        );
    }
}
