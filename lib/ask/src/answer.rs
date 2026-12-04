//! Turns the bytes that `OpenAI` streams into the text that the visitor reads.

use std::fmt;

use crate::Language;
use crate::filter::{MarkerFilter, Passed};
pub use crate::sse::Usage;
use crate::sse::{Decoder, Event};
use crate::text::Fixed;

/// Why an answer stopped before its end.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Failure {
    /// The model reported an error in the stream, or the stream is not
    /// readable.
    Event(String),
    /// The model reported that the response failed.
    Failed,
    /// The answer reached the token limit, or a content filter cut it.
    Incomplete,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Event(message) => write!(f, "the model reported an error: {message}"),
            Self::Failed => write!(f, "the model reported that the response failed"),
            Self::Incomplete => write!(f, "the answer was cut before its end"),
        }
    }
}

impl std::error::Error for Failure {}

/// How the stream of the model ended.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum End {
    /// The model wrote its whole answer. The token counts are for the log.
    Completed(Option<Usage>),
    /// The answer stopped early.
    Failed(Failure),
}

/// One answer on its way from `OpenAI` to the visitor.
///
/// The caller owns the connection. It gives every piece of the response body
/// to [`Answer::push`] and sends the returned text to the browser. When the
/// body ends, or [`Answer::end`] is set, or the caller gives up, it sends the
/// text of [`Answer::finish`] too.
///
/// The visitor never gets an empty answer:
///
/// - An answer that is the off-topic marker becomes the fixed off-topic
///   sentence.
/// - A failure before the first text gives the fixed error sentence.
/// - A failure after it ends the answer where it is.
#[derive(Debug)]
pub struct Answer {
    decoder: Decoder,
    filter: MarkerFilter,
    language: Language,
    /// True once any text went to the visitor.
    sent: bool,
    end: Option<End>,
}

impl Answer {
    /// A new answer for a visitor who reads the page in `language`.
    pub fn new(language: Language) -> Self {
        Self {
            decoder: Decoder::default(),
            filter: MarkerFilter::new(),
            language,
            sent: false,
            end: None,
        }
    }

    /// Takes the next bytes of the response body of `OpenAI`. Returns the text
    /// to send to the visitor now, which can be empty.
    pub fn push(&mut self, bytes: &[u8]) -> String {
        let mut text = String::new();
        if self.end.is_some() {
            return text;
        }
        for event in self.decoder.push(bytes) {
            let end = match event {
                Event::Text(piece) => {
                    let passed = self.filter.push(&piece);
                    self.write(passed.as_ref(), &mut text);
                    continue;
                }
                Event::Completed(usage) => End::Completed(usage),
                Event::Incomplete => End::Failed(Failure::Incomplete),
                Event::Failed => End::Failed(Failure::Failed),
                Event::Error(message) => End::Failed(Failure::Event(message)),
            };
            self.end = Some(end);
            break;
        }
        text
    }

    /// How the stream ended. `None` while the model still writes. Once this
    /// is set, the caller can stop reading.
    pub fn end(&self) -> Option<&End> {
        self.end.as_ref()
    }

    /// The answer is over, for any reason. Returns the last text to send:
    /// what the filter still held back, or the error sentence when the visitor
    /// got no text at all.
    pub fn finish(mut self) -> String {
        let mut text = String::new();
        let held = self.filter.finish();
        self.write(held.as_ref(), &mut text);
        if !self.sent {
            text.push_str(Fixed::Error.text(self.language));
        }
        text
    }

    fn write(&mut self, passed: Option<&Passed>, out: &mut String) {
        let text = match passed {
            None => return,
            Some(Passed::Text(text)) => text.as_str(),
            Some(Passed::OffTopic) => Fixed::OffTopic.text(self.language),
        };
        if !text.is_empty() {
            self.sent = true;
            out.push_str(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::sse::tests::{completed, delta, error, stream};

    /// Gives each event to a new answer as one piece of the body, and returns
    /// the texts for the visitor, without the empty ones.
    fn answer(events: &[Value], language: Language) -> Vec<String> {
        let mut answer = Answer::new(language);
        let mut texts: Vec<String> = events
            .iter()
            .map(|event| answer.push(&stream(std::slice::from_ref(event))))
            .collect();
        texts.push(answer.finish());
        texts.retain(|text| !text.is_empty());
        texts
    }

    #[test]
    fn the_answer_arrives_in_pieces() {
        let events = [delta(1, "Go, "), delta(2, "Python."), completed(3)];
        assert_eq!(answer(&events, Language::En), ["Go, ", "Python."]);
    }

    #[test]
    fn the_marker_becomes_the_fixed_sentence_in_the_page_language() {
        let events = [delta(1, "OFF_"), delta(2, "TOPIC"), completed(3)];
        assert_eq!(
            answer(&events, Language::En),
            [Fixed::OffTopic.text(Language::En)]
        );
        assert_eq!(
            answer(&events, Language::Pt),
            [Fixed::OffTopic.text(Language::Pt)]
        );
    }

    #[test]
    fn a_stream_with_no_event_gives_the_error_text() {
        // The caller gets here when the request fails, or runs out of time.
        assert_eq!(answer(&[], Language::Es), [Fixed::Error.text(Language::Es)]);
    }

    #[test]
    fn an_error_event_before_any_text_gives_the_error_text() {
        assert_eq!(
            answer(&[error(1)], Language::En),
            [Fixed::Error.text(Language::En)]
        );
    }

    #[test]
    fn an_error_event_after_some_text_ends_the_answer_there() {
        let events = [delta(1, "He uses Go"), error(2), delta(3, " and more")];
        assert_eq!(answer(&events, Language::En), ["He uses Go"]);
    }

    #[test]
    fn an_answer_with_no_text_gives_the_error_text() {
        assert_eq!(
            answer(&[completed(1)], Language::En),
            [Fixed::Error.text(Language::En)]
        );
    }

    #[test]
    fn text_that_looked_like_the_marker_is_sent_at_the_end() {
        let events = [delta(1, "OFF_"), completed(2)];
        assert_eq!(answer(&events, Language::En), ["OFF_"]);
    }

    #[test]
    fn the_end_says_how_the_stream_ended() {
        let mut good = Answer::new(Language::En);
        assert_eq!(good.end(), None);
        good.push(&stream(&[delta(1, "Yes."), completed(2)]));
        assert!(
            matches!(good.end(), Some(End::Completed(Some(usage))) if usage.input_tokens == 8000),
            "{:?}",
            good.end()
        );

        let mut bad = Answer::new(Language::En);
        bad.push(&stream(&[error(1)]));
        let end = bad.end().expect("an error event ends the stream");
        assert_eq!(*end, End::Failed(Failure::Event("stub error".to_owned())));
        assert_eq!(
            Failure::Incomplete.to_string(),
            "the answer was cut before its end"
        );
    }

    #[test]
    fn one_piece_of_the_body_can_hold_many_events() {
        let mut answer = Answer::new(Language::En);
        let body = stream(&[delta(1, "Go, "), delta(2, "Python."), completed(3)]);
        assert_eq!(answer.push(&body), "Go, Python.");
        assert_eq!(answer.finish(), "");
    }
}
