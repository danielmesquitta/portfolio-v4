//! What the Ask AI panel and the server share: the shape of a conversation,
//! its size limits, and the endpoint that the panel calls.
//!
//! The code that answers a question runs only on the server. It is in
//! `src/server/ask.rs`.

use leptos::prelude::*;
use leptos::server_fn::codec::{Json, StreamingText, TextStream};
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;

/// The longest question the panel sends and the server accepts.
pub(crate) const MAX_QUESTION_CHARS: usize = 500;

/// How many messages of the conversation the panel sends with a question. The
/// model sees no older message, so a long conversation forgets its start.
pub(crate) const MAX_TURNS: usize = 10;

/// The longest earlier answer the server accepts back. A real answer is far
/// shorter. The cap stops a forged request from sending a huge text to the model.
pub(crate) const MAX_ANSWER_CHARS: usize = 4_000;

/// Who wrote a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Role {
    Visitor,
    Assistant,
}

/// One message of the conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Turn {
    pub(crate) role: Role,
    pub(crate) text: String,
}

/// Answers the last question of `turns` about Daniel's work, as a stream of
/// text pieces.
///
/// `turns` is the conversation so far, oldest first, and ends with the new
/// question. `locale` is the language of the page. The model answers in the
/// language of the question.
///
/// These cases get a normal answer in `locale` instead of an error, so the
/// panel shows them like any answer: the question is too long, no API key is
/// set, a limit is reached, the store that counts the questions does not
/// answer, the question is not about Daniel, or the model fails before its
/// first word.
///
/// # Errors
///
/// Returns an error when the request does not reach the server, cannot be
/// read, or holds a conversation that the panel would never send.
// A fixed address, `/api/ask`, instead of the default with a hash at the end.
// It stays the same from build to build, so a script can call it.
#[server(endpoint = "ask", input = Json, output = StreamingText)]
pub(crate) async fn ask(turns: Vec<Turn>, locale: Locale) -> Result<TextStream, ServerFnError> {
    // `#[server]` keeps this body only in the server build, so the browser
    // build never names the `server` module.
    crate::server::ask::answer(turns, locale).await
}
