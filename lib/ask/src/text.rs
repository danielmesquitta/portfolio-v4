//! The fixed answers of the chat, in each language of the site.
//!
//! `build.rs` copies them from `site/locales/*.json`, so the Worker shows the same
//! sentences as the site would.

use crate::Language;

include!(concat!(env!("OUT_DIR"), "/fixed_texts.rs"));

/// A case that gets a fixed sentence instead of an answer from the model.
///
/// The order is the order of `KEYS` in `build.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fixed {
    /// The question has too many characters.
    TooLong,
    /// The Worker has no API key, or the dev server found no Worker.
    NotConnected,
    /// This visitor asked too many questions in a short time.
    RateLimited,
    /// The site reached its limit for the day.
    DailyLimit,
    /// The store that counts the questions gave no answer.
    Unavailable,
    /// The question is not about Daniel.
    OffTopic,
    /// The model failed before its first word.
    Error,
}

impl Fixed {
    /// The sentence for this case in `language`.
    pub fn text(self, language: Language) -> &'static str {
        let row = match self {
            Self::TooLong => 0,
            Self::NotConnected => 1,
            Self::RateLimited => 2,
            Self::DailyLimit => 3,
            Self::Unavailable => 4,
            Self::OffTopic => 5,
            Self::Error => 6,
        };
        let column = match language {
            Language::En => 0,
            Language::Pt => 1,
            Language::Es => 2,
        };
        TEXTS[row][column]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_case_has_a_sentence_in_each_language() {
        assert_eq!(
            Fixed::OffTopic.text(Language::En),
            "I can only answer questions about Daniel's work and background."
        );
        assert!(
            Fixed::TooLong.text(Language::Pt).contains("500"),
            "the Portuguese text names the limit"
        );
        for row in TEXTS {
            let [english, portuguese, spanish] = row;
            assert!(!english.is_empty(), "an English text is empty");
            assert_ne!(english, portuguese, "{english:?} has no translation");
            assert_ne!(english, spanish, "{english:?} has no translation");
        }
    }
}
