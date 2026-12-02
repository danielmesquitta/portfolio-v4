//! The server endpoint behind the Ask AI panel.
//!
//! The panel sends the conversation, and the endpoint streams the answer of an
//! `OpenAI` model back as text. The model answers only about Daniel, from the
//! `LinkedIn` profile, the resume, and the text of this site.
//!
//! - `knowledge`: the rules and the facts the model gets.
//! - `limit`: how many questions a visitor and the whole site may ask.
//! - `openai`: the call to the model.
//! - `state`: the settings, and what the server keeps between requests.

use leptos::prelude::*;
use leptos::server_fn::codec::{Json, StreamingText, TextStream};
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;

#[cfg(all(test, feature = "ssr"))]
mod eval;
#[cfg(feature = "ssr")]
mod knowledge;
#[cfg(feature = "ssr")]
mod limit;
#[cfg(feature = "ssr")]
mod openai;
#[cfg(feature = "ssr")]
mod state;

#[cfg(feature = "ssr")]
pub use state::{AskConfigError, AskState};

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
    use futures::StreamExt;

    use crate::i18n::td_string;
    use limit::Verdict;

    let state = use_context::<AskState>()
        .ok_or_else(|| ServerFnError::new("the server has no Ask AI state"))?;

    match check_turns(&turns) {
        Ok(()) => {}
        Err(TurnsError::QuestionTooLong) => return Ok(fixed(td_string!(locale, ask_ai.too_long))),
        Err(error) => return Err(ServerFnError::new(error)),
    }
    let Some(model) = state.model() else {
        return Ok(fixed(td_string!(locale, ask_ai.not_connected)));
    };
    match state.limiter().check(client_ip(&state).await?).await {
        Verdict::Allowed => {}
        Verdict::VisitorLimit => return Ok(fixed(td_string!(locale, ask_ai.rate_limited))),
        Verdict::DailyLimit => return Ok(fixed(td_string!(locale, ask_ai.daily_limit))),
        Verdict::Unavailable => return Ok(fixed(td_string!(locale, ask_ai.unavailable))),
    }

    let answer = model.answer(state.knowledge().prompt(), turns, locale);
    Ok(TextStream::new(answer.map(Ok)))
}

/// An answer that is one fixed text.
#[cfg(feature = "ssr")]
fn fixed(text: &'static str) -> TextStream {
    TextStream::new(futures::stream::once(async move { Ok(text.to_owned()) }))
}

/// The address the limits count for this request.
///
/// Behind a proxy every connection comes from the proxy, so the setting
/// `CLIENT_IP_HEADER` names the header where the proxy writes the visitor's
/// address. The last value of the header counts: a proxy appends to a list
/// such as `X-Forwarded-For`, and a visitor can forge the values before it.
#[cfg(feature = "ssr")]
async fn client_ip(state: &AskState) -> Result<std::net::IpAddr, ServerFnError> {
    use std::net::SocketAddr;

    use axum::extract::ConnectInfo;
    use axum::http::HeaderMap;

    if let Some(name) = state.client_ip_header() {
        let headers: HeaderMap = leptos_axum::extract().await?;
        let from_proxy = headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.rsplit(',').next())
            .and_then(|value| value.trim().parse().ok());
        if let Some(ip) = from_proxy {
            return Ok(ip);
        }
    }
    let ConnectInfo(address): ConnectInfo<SocketAddr> = leptos_axum::extract().await?;
    Ok(address.ip())
}

/// Why the server refuses a conversation.
#[cfg(feature = "ssr")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TurnsError {
    /// There is no message.
    Empty,
    /// There are more than [`MAX_TURNS`] messages.
    TooMany,
    /// The last message is not from the visitor, so there is no question.
    NoQuestion,
    /// The new question has more than [`MAX_QUESTION_CHARS`] characters.
    QuestionTooLong,
    /// An earlier message is longer than the panel can send.
    HistoryTooLong,
}

#[cfg(feature = "ssr")]
impl std::fmt::Display for TurnsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let reason = match self {
            Self::Empty => "the conversation is empty",
            Self::TooMany => "the conversation has too many messages",
            Self::NoQuestion => "the last message is not a question from the visitor",
            Self::QuestionTooLong => "the question is too long",
            Self::HistoryTooLong => "an earlier message is too long",
        };
        f.write_str(reason)
    }
}

#[cfg(feature = "ssr")]
impl std::error::Error for TurnsError {}

/// Checks that a conversation has the shape the panel sends.
#[cfg(feature = "ssr")]
fn check_turns(turns: &[Turn]) -> Result<(), TurnsError> {
    let Some((question, history)) = turns.split_last() else {
        return Err(TurnsError::Empty);
    };
    if turns.len() > MAX_TURNS {
        return Err(TurnsError::TooMany);
    }
    if question.role != Role::Visitor {
        return Err(TurnsError::NoQuestion);
    }
    if question.text.chars().count() > MAX_QUESTION_CHARS {
        return Err(TurnsError::QuestionTooLong);
    }
    let too_long = |turn: &Turn| {
        let limit = match turn.role {
            Role::Visitor => MAX_QUESTION_CHARS,
            Role::Assistant => MAX_ANSWER_CHARS,
        };
        turn.text.chars().count() > limit
    };
    if history.iter().any(too_long) {
        return Err(TurnsError::HistoryTooLong);
    }
    Ok(())
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    fn turn(role: Role, text: &str) -> Turn {
        Turn {
            role,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_conversation_that_ends_with_a_question_passes() {
        let turns = [
            turn(Role::Visitor, "Where does he work?"),
            turn(Role::Assistant, "At Reddit."),
            turn(Role::Visitor, "Since when?"),
        ];
        assert_eq!(check_turns(&turns), Ok(()));
    }

    #[test]
    fn a_conversation_without_a_question_fails() {
        assert_eq!(check_turns(&[]), Err(TurnsError::Empty));
        let answer_last = [
            turn(Role::Visitor, "Where does he work?"),
            turn(Role::Assistant, "At Reddit."),
        ];
        assert_eq!(check_turns(&answer_last), Err(TurnsError::NoQuestion));
    }

    #[test]
    fn the_sizes_have_limits() {
        let long_question = "a".repeat(MAX_QUESTION_CHARS + 1);
        assert_eq!(
            check_turns(&[turn(Role::Visitor, &long_question)]),
            Err(TurnsError::QuestionTooLong)
        );
        // Characters count, not bytes: "ã" is two bytes.
        let at_the_limit = "ã".repeat(MAX_QUESTION_CHARS);
        assert_eq!(check_turns(&[turn(Role::Visitor, &at_the_limit)]), Ok(()));

        let long_answer = "a".repeat(MAX_ANSWER_CHARS + 1);
        let forged = [
            turn(Role::Assistant, &long_answer),
            turn(Role::Visitor, "And then?"),
        ];
        assert_eq!(check_turns(&forged), Err(TurnsError::HistoryTooLong));

        let many: Vec<Turn> = (0..=MAX_TURNS).map(|_| turn(Role::Visitor, "Hi")).collect();
        assert_eq!(check_turns(&many), Err(TurnsError::TooMany));
        assert_eq!(check_turns(&many[1..]), Ok(()));
    }
}
