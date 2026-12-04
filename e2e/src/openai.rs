//! A local stand-in for the `OpenAI` API.
//!
//! `make e2e` sets `OPENAI_BASE_URL` to an address on this machine, for the
//! Ask AI Worker and for the tests (`e2e/run.sh`). The Worker then sends its
//! requests to [`start`]'s server instead of `OpenAI`. The answer depends only on the
//! request, so a test knows what to expect:
//!
//! - A last question with the word "poem" gets the off-topic marker, which the
//!   Worker turns into its fixed sentence.
//! - Every other question gets [`ANSWER`], then the number of messages in the
//!   conversation, such as "(messages: 3)". This proves that the panel sent the
//!   earlier messages.

use std::net::TcpListener;
use std::sync::OnceLock;

use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

/// The start of every normal answer.
pub const ANSWER: &str = "Go, Python, and TypeScript.";

/// The answer the site must show for a conversation with `messages` messages.
#[must_use]
pub fn answer_for(messages: usize) -> String {
    format!("{ANSWER} (messages: {messages})")
}

/// Starts the server, once for the whole test run.
///
/// Every test that asks a question calls this first. Tests run at the same
/// time, and only the first call starts the server.
///
/// # Panics
///
/// Panics when `OPENAI_BASE_URL` is not set or has no local address, or when
/// the port is in use. Run the tests with `make e2e`, which sets the variable.
pub fn start() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        let base_url = std::env::var("OPENAI_BASE_URL")
            .expect("OPENAI_BASE_URL is not set: run the browser tests with `make e2e`");
        let address = base_url
            .strip_prefix("http://")
            .and_then(|rest| rest.split('/').next())
            .unwrap_or_else(|| panic!("OPENAI_BASE_URL {base_url:?} is not an http:// address"));
        // Bound here, not in the thread, so the port is open before the test
        // goes on to ask its question.
        let listener = TcpListener::bind(address)
            .unwrap_or_else(|error| panic!("cannot listen on {address}: {error}"));
        listener
            .set_nonblocking(true)
            .expect("a new listener can be made non-blocking");
        // A thread with a runtime of its own: each test has its own runtime,
        // which stops at the end of that test, and the server must live on.
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().expect("a Tokio runtime starts");
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener)
                    .expect("the listener moves into the runtime");
                let app = Router::new().route("/v1/responses", post(responses));
                axum::serve(listener, app)
                    .await
                    .expect("the stand-in server runs until the tests end");
            });
        });
    });
}

/// Answers one Responses API request with a stream of events.
async fn responses(Json(request): Json<Value>) -> impl IntoResponse {
    let conversation: Vec<&Value> = request["input"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| matches!(item["role"].as_str(), Some("user" | "assistant")))
        .collect();
    let question = conversation
        .last()
        .and_then(|item| item["content"].as_str())
        .unwrap_or_default();

    let pieces: Vec<String> = if question.to_lowercase().contains("poem") {
        vec!["OFF_".to_owned(), "TOPIC".to_owned()]
    } else {
        vec![
            "Go, Python, ".to_owned(),
            "and TypeScript.".to_owned(),
            format!(" (messages: {})", conversation.len()),
        ]
    };

    let mut events: Vec<Value> = pieces
        .iter()
        .zip(1..)
        .map(|(piece, sequence_number): (&String, u32)| {
            json!({
                "type": "response.output_text.delta",
                "sequence_number": sequence_number,
                "item_id": "msg_1",
                "output_index": 0,
                "content_index": 0,
                "delta": piece,
                "logprobs": [],
            })
        })
        .collect();
    events.push(json!({
        "type": "response.completed",
        "sequence_number": events.len() + 1,
        "response": {
            "id": "resp_1",
            "object": "response",
            "created_at": 1_780_000_000,
            "status": "completed",
            "model": request["model"],
            "output": [],
            "usage": {
                "input_tokens": 0,
                "input_tokens_details": { "cached_tokens": 0 },
                "output_tokens": 0,
                "output_tokens_details": { "reasoning_tokens": 0 },
                "total_tokens": 0,
            },
        },
    }));

    let lines: Vec<String> = events
        .iter()
        .map(|event| {
            let name = event["type"].as_str().unwrap_or_default();
            format!("event: {name}\ndata: {event}\n\n")
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "text/event-stream")],
        lines.concat(),
    )
}
