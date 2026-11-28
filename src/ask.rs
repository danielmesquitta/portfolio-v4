//! The server endpoint behind the Ask AI panel.
//!
//! No language model is connected yet, so the endpoint returns a fixed,
//! translated answer. To connect a model, replace the body of `ask` only: the
//! panel and the request format stay the same.

use leptos::prelude::*;

use crate::i18n::Locale;

/// The longest question the panel sends and the server accepts.
pub(crate) const MAX_QUESTION_CHARS: usize = 500;

/// Answers a visitor's question about Daniel's work, in `locale`.
///
/// # Errors
///
/// Returns an error when the request does not reach the server or cannot be
/// read. A question that is too long gets a normal answer that says so.
#[server]
pub(crate) async fn ask(question: String, locale: Locale) -> Result<String, ServerFnError> {
    use crate::i18n::td_string;

    let answer = if question.chars().count() > MAX_QUESTION_CHARS {
        td_string!(locale, ask_ai.too_long)
    } else {
        td_string!(locale, ask_ai.not_connected)
    };
    Ok(answer.to_string())
}
