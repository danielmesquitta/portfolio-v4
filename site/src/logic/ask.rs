//! What the Ask AI panel shares with the program that answers: the shape of a
//! conversation, its size limits, and the endpoint that the panel calls.
//!
//! The shapes and the limits come from the `ask` crate. The Cloudflare Worker
//! in `worker/` uses the same crate, so the two can never disagree.

pub(crate) use ask::{Language, MAX_ANSWER_CHARS, MAX_QUESTION_CHARS, MAX_TURNS, Role, Turn};
use leptos::prelude::*;
use leptos::server_fn::codec::{Json, StreamingText, TextStream};

use crate::i18n::Locale;

/// The language of the page, in the form the endpoint takes.
pub(crate) fn language(locale: Locale) -> Language {
    match locale {
        Locale::en => Language::En,
        Locale::pt => Language::Pt,
        Locale::es => Language::Es,
    }
}

/// Answers the last question of `turns` about Daniel's work, as a stream of
/// text pieces.
///
/// `turns` is the conversation so far, oldest first, and ends with the new
/// question. `locale` is the language of the page. The model answers in the
/// language of the question.
///
/// The browser sends this call to `/api/ask`. Who answers there depends on
/// where the site runs:
///
/// - On Cloudflare: the Worker in `worker/`. It reads the same JSON, which is
///   `ask::Question`, so keep the arguments here the same as its fields.
/// - On a developer machine: the body below, which passes the question on to
///   a Worker on the same machine.
///
/// These cases get a normal answer in the language of the page instead of an
/// error, so the panel shows them like any answer: the question is too long,
/// no API key is set, a limit is reached, the store that counts the questions
/// does not answer, the question is not about Daniel, or the model fails
/// before its first word.
///
/// # Errors
///
/// Returns an error when the request does not reach the endpoint, cannot be
/// read, or holds a conversation that the panel would never send.
// A fixed address, `/api/ask`, instead of the default with a hash at the end.
// The Worker answers at this address, so it must not change with a build.
#[server(endpoint = "ask", input = Json, output = StreamingText)]
pub(crate) async fn ask(turns: Vec<Turn>, locale: Language) -> Result<TextStream, ServerFnError> {
    // `#[server]` keeps this body only in the dev server build, so the browser
    // build never names the `server` module.
    crate::server::ask::forward(turns, locale).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_locale_has_its_language() {
        assert_eq!(language(Locale::en), Language::En);
        assert_eq!(language(Locale::pt), Language::Pt);
        assert_eq!(language(Locale::es), Language::Es);
    }
}
