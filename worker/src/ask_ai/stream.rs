//! The call to `OpenAI`, as the stream of text that the visitor reads.

use std::time::Duration;

use ask::Question;
use ask::answer::{Answer, End};
use ask::openai::{ANSWER_TIMEOUT, Model, request_body, responses_url};
use futures::{Stream, StreamExt};
use wasm_bindgen::JsValue;
use worker::{
    AbortController, ByteStream, Date, Fetch, Headers, Method, Request, RequestInit, Result,
};

use crate::within;

/// Everything one request to the model needs.
pub(crate) struct Call {
    pub(crate) api_key: String,
    /// Another server than `OpenAI`. The browser tests point it at a stand-in.
    pub(crate) base_url: Option<String>,
    pub(crate) model: Model,
    pub(crate) prompt: &'static str,
    pub(crate) question: Question,
}

impl Call {
    /// The answer as a stream of text pieces, for the body of the response.
    ///
    /// The request to `OpenAI` starts when Cloudflare reads the first piece.
    /// The stream never fails: a failure before the first text gives the
    /// fixed error sentence, and a failure after it ends the answer where it
    /// is. When the visitor closes the tab, Cloudflare drops the stream, and
    /// that ends the request to `OpenAI`.
    pub(crate) fn into_stream(self) -> impl Stream<Item = Result<Vec<u8>>> + 'static {
        let reader = Reader {
            answer: Some(Answer::new(self.question.locale)),
            call: Some(self),
            body: None,
            abort: Abort(Some(AbortController::default())),
            clock: Clock::start(),
        };
        futures::stream::unfold(reader, |mut reader| async move {
            let text = reader.next_text().await?;
            Some((Ok(text.into_bytes()), reader))
        })
    }
}

/// Ends the request to `OpenAI` when the reader goes away, for any reason: the
/// answer is over, the time ran out, or the visitor left.
struct Abort(Option<AbortController>);

impl Abort {
    fn now(&mut self) {
        if let Some(controller) = self.0.take() {
            controller.abort();
        }
    }
}

impl Drop for Abort {
    fn drop(&mut self) {
        self.now();
    }
}

/// The times of one answer, in milliseconds since 1970. They show in the log
/// where a slow answer waited: for `OpenAI` to accept the request, for the
/// model to start writing, or for the text itself.
struct Clock {
    start: u64,
    connected: Option<u64>,
    first_word: Option<u64>,
}

impl Clock {
    fn start() -> Self {
        Self {
            start: now(),
            connected: None,
            first_word: None,
        }
    }

    /// The time that is left for this answer, or `None` when it ran out.
    fn remaining(&self) -> Option<Duration> {
        let used = Duration::from_millis(now().saturating_sub(self.start));
        ANSWER_TIMEOUT
            .checked_sub(used)
            .filter(|left| !left.is_zero())
    }

    /// The seconds from the start to `time`, for the log.
    fn seconds(&self, time: Option<u64>) -> f64 {
        let elapsed = time.unwrap_or(self.start).saturating_sub(self.start);
        Duration::from_millis(elapsed).as_secs_f64()
    }
}

fn now() -> u64 {
    Date::now().as_millis()
}

/// Reads the answer of the model piece by piece.
struct Reader {
    /// The request that is not sent yet. `None` after the first step.
    call: Option<Call>,
    /// The response body of `OpenAI`, once the request was accepted.
    body: Option<ByteStream>,
    /// `None` once the answer is over.
    answer: Option<Answer>,
    abort: Abort,
    clock: Clock,
}

impl Reader {
    /// Waits for the next text for the visitor. `None` ends the stream.
    async fn next_text(&mut self) -> Option<String> {
        loop {
            // No answer left means the last text is already out.
            let answer = self.answer.as_mut()?;
            if answer.end().is_some() {
                return self.finish();
            }
            let Some(remaining) = self.clock.remaining() else {
                worker::console_warn!("Ask AI: no full answer in {ANSWER_TIMEOUT:?}");
                return self.finish();
            };

            let Some(body) = self.body.as_mut() else {
                // The first step: send the request.
                let call = self.call.take()?;
                let controller = self.abort.0.as_ref()?;
                match within(remaining, call.send(controller)).await {
                    Some(Ok(body)) => {
                        self.clock.connected = Some(now());
                        self.body = Some(body);
                        continue;
                    }
                    Some(Err(error)) => {
                        worker::console_warn!("Ask AI: the model call failed: {error}");
                    }
                    None => worker::console_warn!("Ask AI: no answer in {ANSWER_TIMEOUT:?}"),
                }
                return self.finish();
            };

            match within(remaining, body.next()).await {
                Some(Some(Ok(bytes))) => {
                    let text = answer.push(&bytes);
                    if !text.is_empty() {
                        self.clock.first_word.get_or_insert_with(now);
                        return Some(text);
                    }
                }
                Some(Some(Err(error))) => {
                    worker::console_warn!("Ask AI: the stream of the model broke: {error}");
                    return self.finish();
                }
                // The body ended.
                Some(None) => return self.finish(),
                // The time ran out. The next round of the loop writes that to
                // the log and ends the answer.
                None => {}
            }
        }
    }

    /// Ends the answer. Returns the last text for the visitor, if there is any.
    fn finish(&mut self) -> Option<String> {
        let answer = self.answer.take()?;
        self.abort.now();
        match answer.end() {
            Some(End::Completed(Some(usage))) => worker::console_log!(
                "Ask AI: {} input tokens ({} from the cache), {} output tokens ({} for \
                 reasoning). Connected after {:.1} s, first word after {:.1} s, done after \
                 {:.1} s.",
                usage.input_tokens,
                usage.cached_tokens,
                usage.output_tokens,
                usage.reasoning_tokens,
                self.clock.seconds(self.clock.connected),
                self.clock.seconds(self.clock.first_word),
                self.clock.seconds(Some(now())),
            ),
            Some(End::Failed(failure)) => {
                worker::console_warn!("Ask AI: the model call failed: {failure}");
            }
            _ => {}
        }
        let text = answer.finish();
        (!text.is_empty()).then_some(text)
    }
}

impl Call {
    /// Sends the request and returns the body of the response, which is the
    /// event stream of the model.
    async fn send(self, controller: &AbortController) -> Result<ByteStream> {
        let model = &self.model;
        let body = request_body(
            model,
            self.prompt,
            &self.question.turns,
            self.question.locale,
        );
        let headers = Headers::new();
        headers.set("authorization", &format!("Bearer {}", self.api_key))?;
        headers.set("content-type", "application/json")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(JsValue::from_str(&body)));
        let url = responses_url(self.base_url.as_deref());
        let request = Request::new_with_init(&url, &init)?;

        let mut response = Fetch::Request(request)
            .send_with_signal(&controller.signal())
            .await?;
        let status = response.status_code();
        if !(200..300).contains(&status) {
            // The body of an error can repeat the request, so only the status
            // goes to the log.
            return Err(format!("OpenAI answered with status {status}").into());
        }
        response.stream()
    }
}
