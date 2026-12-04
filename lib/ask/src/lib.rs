//! Every Ask AI rule that needs no network.
//!
//! Three programs use this crate:
//!
//! - The browser build of the site: the shape of a conversation and its size
//!   limits (this file).
//! - The Cloudflare Worker in `worker/`, which answers the questions: the
//!   limits, the filter, the request to `OpenAI`, and the reader of its
//!   answer (the `server` feature).
//! - The binary of the site: the fixed answers for the dev server, and the
//!   builder of the prompt, which reads the PDFs in `knowledge/` (the
//!   `prompt` feature).
//!
//! Nothing in `src/` opens a connection or reads a clock, so plain
//! `cargo test` runs every test. `tests/eval.rs` is the one test that calls
//! the real model, and only `make ask-eval` runs it.

use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
pub mod answer;
#[cfg(feature = "server")]
mod filter;
#[cfg(feature = "server")]
pub mod limit;
#[cfg(feature = "server")]
pub mod openai;
#[cfg(feature = "prompt")]
pub mod prompt;
#[cfg(feature = "server")]
mod sse;
#[cfg(feature = "server")]
pub mod text;
#[cfg(feature = "server")]
pub mod turns;

#[cfg(feature = "server")]
pub use filter::OFF_TOPIC_MARKER;

/// The longest question the panel sends and the Worker accepts.
pub const MAX_QUESTION_CHARS: usize = 500;

/// How many messages of the conversation the panel sends with a question. The
/// model sees no older message, so a long conversation forgets its start.
pub const MAX_TURNS: usize = 10;

/// The longest earlier answer the Worker accepts back. A real answer is far
/// shorter. The cap stops a forged request from sending a huge text to the model.
pub const MAX_ANSWER_CHARS: usize = 4_000;

/// Who wrote a message.
#[expect(
    clippy::exhaustive_enums,
    reason = "a conversation has two sides, and the site matches on both"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// The visitor who asks.
    Visitor,
    /// The model that answers.
    Assistant,
}

/// One message of the conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    /// Who wrote the message.
    pub role: Role,
    /// The message.
    pub text: String,
}

/// A language of the site. The request carries it as `en`, `pt`, or `es`.
#[expect(
    clippy::exhaustive_enums,
    reason = "the site and the Worker match on every language"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// English.
    En,
    /// Portuguese.
    Pt,
    /// Spanish.
    Es,
}

/// The body of a request to `/api/ask`, as JSON.
///
/// The panel sends it through the server function `ask` of the site crate,
/// which has an argument for each field. Keep the two the same.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// The conversation so far, oldest first. It ends with the new question.
    pub turns: Vec<Turn>,
    /// The language of the page.
    pub locale: Language,
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;

    #[test]
    fn a_question_reads_the_json_that_the_panel_sends() {
        let body = r#"{"turns":[{"role":"Visitor","text":"Hi"}],"locale":"pt"}"#;
        let question: Question = serde_json::from_str(body).expect("the body is valid");
        assert_eq!(
            question,
            Question {
                turns: vec![Turn {
                    role: Role::Visitor,
                    text: "Hi".to_owned(),
                }],
                locale: Language::Pt,
            }
        );
        assert_eq!(
            serde_json::to_string(&question).expect("a question serializes"),
            body
        );
    }
}
