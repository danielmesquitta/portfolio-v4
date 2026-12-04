//! The Ask AI chat: `POST /api/ask`.
//!
//! It checks the conversation, counts the question against the limits, asks
//! an `OpenAI` model, and streams the answer back as text.
//!
//! This folder is the thin layer that talks to Cloudflare and to `OpenAI`.
//! The rules are in the `ask` crate (`lib/ask/`), where plain `cargo test`
//! runs their tests:
//!
//! - `ask::turns`: which conversations the Worker accepts.
//! - `ask::limit`: how many questions a visitor and the site may ask.
//! - `ask::openai`: the request to the model.
//! - `ask::answer`: how the stream of the model becomes the text of the answer.
//!
//! The browser calls this endpoint through the Leptos server function `ask`
//! (`site/src/logic/ask.rs`). It sends the JSON of [`ask::Question`], reads a
//! body with a 2xx status as a stream of text, and takes a 4xx or 5xx status
//! as an error.
//!
//! No PDF is read here: that would pass the CPU time of one request. The
//! prompt is a text that `build.rs` put into the build.

use ask::Question;
use ask::limit::Verdict;
use ask::openai::Model;
use ask::text::Fixed;
use ask::turns::{TurnsError, check_turns};
use worker::{Env, Headers, Request, Response, Result};

use crate::setting;

mod limiter;
mod stream;

/// The address of this endpoint.
pub(crate) const PATH: &str = "/api/ask";

/// The rules and what the model knows about Daniel, as one text.
const PROMPT: &str = include_str!(concat!(env!("OUT_DIR"), "/prompt.txt"));

/// The largest request body the Worker reads. A conversation that passes
/// [`check_turns`] is smaller: ten messages of at most 4,000 characters.
const MAX_BODY_BYTES: usize = 256 * 1024;

/// Answers the last question of the conversation in `request`.
///
/// These cases get a normal answer in the language of the page instead of an
/// error, so the panel shows them like any answer: the question is too long,
/// no API key is set, a limit is reached, the store that counts the questions
/// does not answer, the question is not about Daniel, or the model fails
/// before its first word.
pub(crate) async fn answer(mut request: Request, env: &Env) -> Result<Response> {
    let announced = request
        .headers()
        .get("content-length")?
        .and_then(|length| length.parse::<usize>().ok());
    if announced.is_some_and(|length| length > MAX_BODY_BYTES) {
        return Response::error("The request is too large", 413);
    }
    let body = request.bytes().await?;
    if body.len() > MAX_BODY_BYTES {
        return Response::error("The request is too large", 413);
    }
    let Ok(question) = serde_json::from_slice::<Question>(&body) else {
        return Response::error("The request is not a conversation", 400);
    };
    let language = question.locale;

    match check_turns(&question.turns) {
        Ok(()) => {}
        Err(TurnsError::QuestionTooLong) => return fixed(Fixed::TooLong.text(language)),
        Err(error) => return Response::error(error.to_string(), 400),
    }
    let Some(api_key) = setting(env, "OPENAI_API_KEY") else {
        return fixed(Fixed::NotConnected.text(language));
    };
    match limiter::check(env, &request).await {
        Verdict::Allowed => {}
        Verdict::VisitorLimit => return fixed(Fixed::RateLimited.text(language)),
        Verdict::DailyLimit => return fixed(Fixed::DailyLimit.text(language)),
        // Also for a verdict that a newer `ask` crate adds: without a clear
        // "allowed", the question must not reach the model.
        _ => return fixed(Fixed::Unavailable.text(language)),
    }

    let call = stream::Call {
        api_key,
        base_url: setting(env, "OPENAI_BASE_URL"),
        model: model(env),
        prompt: PROMPT,
        question,
    };
    with_text_headers(Response::from_stream(call.into_stream())?)
}

/// The model that the settings describe. An effort that the API does not know
/// gives the default effort, with a line in the log.
fn model(env: &Env) -> Model {
    let name = setting(env, "OPENAI_MODEL");
    let effort = setting(env, "OPENAI_REASONING_EFFORT");
    Model::from_settings(name.as_deref(), effort.as_deref()).unwrap_or_else(|unknown| {
        let model = Model::with_default_effort(name.as_deref());
        worker::console_warn!(
            "Ask AI: unknown OPENAI_REASONING_EFFORT {unknown:?}, using {}",
            model.effort
        );
        model
    })
}

/// An answer that is one fixed text.
fn fixed(text: &'static str) -> Result<Response> {
    with_text_headers(Response::ok(text)?)
}

/// Marks a response as plain text that nothing on the way may keep or change.
fn with_text_headers(response: Response) -> Result<Response> {
    let headers = Headers::new();
    headers.set("content-type", "text/plain; charset=utf-8")?;
    // `no-transform` stops Cloudflare from compressing the answer. A
    // compressor collects text before it sends any, so the words would arrive
    // in bursts.
    headers.set("cache-control", "no-store, no-transform")?;
    headers.set("x-content-type-options", "nosniff")?;
    Ok(response.with_headers(headers))
}
