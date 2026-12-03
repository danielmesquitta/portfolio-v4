//! The call to `OpenAI`: one request to the Responses API, read as a stream.

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_openai::Client;
use async_openai::config::OpenAIConfig;
use async_openai::error::OpenAIError;
use async_openai::types::responses::{
    CreateResponse, CreateResponseArgs, EasyInputContent, EasyInputMessage, InputItem, InputParam,
    MessageType, Reasoning, ReasoningEffort, ResponseStreamEvent, Role as ApiRole,
};
use futures::channel::mpsc;
use futures::{SinkExt, Stream, StreamExt};
use leptos::logging::{log, warn};

use super::knowledge::OFF_TOPIC_MARKER;
use crate::i18n::{Locale, td_string};
use crate::logic::ask::{Role, Turn};

/// The most tokens one answer may use. Reasoning tokens count too, so the
/// visible answer is shorter. A higher value raises the cost of the most
/// expensive question.
const MAX_OUTPUT_TOKENS: u32 = 2_000;

/// How long one answer may take from the request to the last word.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// How many text pieces may wait for the browser before the reader pauses.
const BUFFERED_PIECES: usize = 32;

/// The model that answers, and how to reach it.
#[derive(Debug)]
pub(crate) struct Model {
    client: Client<OpenAIConfig>,
    name: String,
    effort: ReasoningEffort,
}

impl Model {
    /// `base_url` replaces the address of `OpenAI`. The tests point it at a
    /// local server.
    pub(crate) fn new(
        api_key: &str,
        base_url: Option<&str>,
        name: String,
        effort: ReasoningEffort,
    ) -> Self {
        let mut config = OpenAIConfig::new().with_api_key(api_key);
        if let Some(base_url) = base_url {
            config = config.with_api_base(base_url);
        }
        Self {
            client: Client::with_config(config),
            name,
            effort,
        }
    }

    /// Asks the model and returns its answer as a stream of text pieces.
    ///
    /// The stream never fails. An unrelated question gives the fixed
    /// `ask_ai.off_topic` text. A failure before the first piece gives the
    /// `ask_ai.error` text. A failure after it ends the answer where it is.
    pub(crate) fn answer(
        self: &Arc<Self>,
        prompt: Arc<str>,
        turns: Vec<Turn>,
        locale: Locale,
    ) -> impl Stream<Item = String> + Send + 'static {
        let (pieces, answer) = mpsc::channel(BUFFERED_PIECES);
        let model = Arc::clone(self);
        // A task of its own, so the timeout also covers a browser that reads
        // slowly, and a closed browser tab ends the request to OpenAI.
        tokio::spawn(async move {
            let mut out = Output {
                pieces,
                filter: MarkerFilter::new(),
                locale,
                sent: false,
            };
            let request = model.request(&prompt, turns, locale);
            let outcome = tokio::time::timeout(ANSWER_TIMEOUT, model.read(request, &mut out)).await;
            match outcome {
                Ok(Ok(())) => {}
                Ok(Err(error)) => warn!("Ask AI: the model call failed: {error}"),
                Err(_) => warn!("Ask AI: no full answer in {ANSWER_TIMEOUT:?}"),
            }
            out.finish().await;
        });
        answer
    }

    /// Builds the request: the prompt, a hint about the language, and the
    /// conversation.
    fn request(&self, prompt: &str, turns: Vec<Turn>, locale: Locale) -> CreateResponse {
        // The prompt is a `developer` message at the very start, and it is the
        // same for every visitor. OpenAI caches a request by its start, so
        // everything that changes comes after it.
        let mut input = vec![
            message(ApiRole::Developer, prompt.to_owned()),
            message(ApiRole::Developer, language_hint(locale)),
        ];
        input.extend(turns.into_iter().map(|turn| {
            let role = match turn.role {
                Role::Visitor => ApiRole::User,
                Role::Assistant => ApiRole::Assistant,
            };
            message(role, turn.text)
        }));

        CreateResponseArgs::default()
            .model(self.name.clone())
            .input(InputParam::Items(input))
            .reasoning(Reasoning {
                effort: Some(self.effort.clone()),
                ..Reasoning::default()
            })
            .max_output_tokens(MAX_OUTPUT_TOKENS)
            // Do not keep the conversation at OpenAI.
            .store(false)
            .build()
            .expect("every field of the request has a valid value")
    }

    /// Sends the request and passes each text piece of the answer to `out`.
    async fn read(&self, request: CreateResponse, out: &mut Output) -> Result<(), ReadError> {
        let start = Instant::now();
        let mut events = self.client.responses().create_stream(request).await?;
        let connected = start.elapsed();
        let mut first_word = None;
        while let Some(event) = events.next().await {
            match event? {
                ResponseStreamEvent::ResponseOutputTextDelta(piece) => {
                    first_word.get_or_insert_with(|| start.elapsed());
                    if out.push(&piece.delta).await == Browser::Gone {
                        return Ok(());
                    }
                }
                ResponseStreamEvent::ResponseCompleted(done) => {
                    if let Some(usage) = done.response.usage {
                        // The times show where a slow answer waited: for
                        // OpenAI to accept the request, for the model to
                        // start writing, or for the text itself.
                        log!(
                            "Ask AI: {} input tokens ({} from the cache), {} output tokens \
                             ({} for reasoning). Connected after {:.1} s, first word after \
                             {:.1} s, done after {:.1} s.",
                            usage.input_tokens,
                            usage.input_tokens_details.cached_tokens,
                            usage.output_tokens,
                            usage.output_tokens_details.reasoning_tokens,
                            connected.as_secs_f32(),
                            first_word.unwrap_or_default().as_secs_f32(),
                            start.elapsed().as_secs_f32(),
                        );
                    }
                    return Ok(());
                }
                ResponseStreamEvent::ResponseIncomplete(_) => return Err(ReadError::Incomplete),
                ResponseStreamEvent::ResponseFailed(_) => return Err(ReadError::Failed),
                ResponseStreamEvent::ResponseError(error) => {
                    return Err(ReadError::Event(error.message));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn message(role: ApiRole, text: String) -> InputItem {
    InputItem::from(EasyInputMessage {
        r#type: MessageType::default(),
        role,
        content: EasyInputContent::Text(text),
        phase: None,
    })
}

/// Tells the model which language the visitor reads the page in. Rule 8 of the
/// prompt says to answer in the language of the question; this decides when
/// the question is too short to tell, such as "Reddit?".
fn language_hint(locale: Locale) -> String {
    let language = match locale {
        Locale::en => "English",
        Locale::pt => "Portuguese",
        Locale::es => "Spanish",
    };
    format!(
        "The visitor reads the website in {language}. \
         Use {language} when the language of the message is not clear."
    )
}

/// Why the answer stopped before its end.
#[derive(Debug)]
enum ReadError {
    /// The request failed, or the stream broke.
    Api(OpenAIError),
    /// The model reported an error in the stream.
    Event(String),
    /// The model reported that the response failed.
    Failed,
    /// The answer reached [`MAX_OUTPUT_TOKENS`], or a content filter cut it.
    Incomplete,
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Api(error) => write!(f, "{error}"),
            Self::Event(message) => write!(f, "the model reported an error: {message}"),
            Self::Failed => write!(f, "the model reported that the response failed"),
            Self::Incomplete => write!(f, "the answer was cut before its end"),
        }
    }
}

impl From<OpenAIError> for ReadError {
    fn from(error: OpenAIError) -> Self {
        Self::Api(error)
    }
}

/// Whether the browser still reads the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Browser {
    Reading,
    Gone,
}

/// The way to the browser: the marker filter, then the channel.
struct Output {
    pieces: mpsc::Sender<String>,
    filter: MarkerFilter,
    locale: Locale,
    /// True once any text went to the browser.
    sent: bool,
}

impl Output {
    /// Passes one piece of the model's answer through the filter.
    async fn push(&mut self, piece: &str) -> Browser {
        let passed = self.filter.push(piece);
        self.send(passed).await
    }

    /// Sends what the filter still holds. If the answer is empty, sends the
    /// error text, so the visitor never sees an empty bubble.
    async fn finish(mut self) {
        let held = self.filter.finish();
        self.send(held).await;
        if !self.sent {
            let error = td_string!(self.locale, ask_ai.error).to_owned();
            self.send(Some(Passed::Text(error))).await;
        }
    }

    async fn send(&mut self, passed: Option<Passed>) -> Browser {
        let text = match passed {
            None => return Browser::Reading,
            Some(Passed::Text(text)) => text,
            Some(Passed::OffTopic) => td_string!(self.locale, ask_ai.off_topic).to_owned(),
        };
        if text.is_empty() {
            return Browser::Reading;
        }
        self.sent = true;
        match self.pieces.send(text).await {
            Ok(()) => Browser::Reading,
            Err(_) => Browser::Gone,
        }
    }
}

/// What the filter lets through for one piece of the answer.
#[derive(Debug, PartialEq, Eq)]
enum Passed {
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
enum MarkerFilter {
    /// The text so far can still become the marker.
    Holding(String),
    /// A normal answer. Every piece passes.
    Passing,
    /// The answer started with the marker. Nothing more passes.
    Blocked,
}

impl MarkerFilter {
    fn new() -> Self {
        Self::Holding(String::new())
    }

    fn push(&mut self, piece: &str) -> Option<Passed> {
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
    fn finish(&mut self) -> Option<Passed> {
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
mod tests;
