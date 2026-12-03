//! Tests for the marker filter, and for the model call against a local server
//! that plays a recorded `OpenAI` event stream.

use std::sync::Mutex;

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

use super::*;

// ---------------------------------------------------------------------------
// The marker filter

/// Feeds the pieces to a new filter and returns everything that passed.
fn filter(pieces: &[&str]) -> Vec<Passed> {
    let mut filter = MarkerFilter::new();
    let mut passed: Vec<Passed> = pieces
        .iter()
        .filter_map(|piece| filter.push(piece))
        .collect();
    passed.extend(filter.finish());
    passed
}

fn text(text: &str) -> Passed {
    Passed::Text(text.to_owned())
}

#[test]
fn a_normal_answer_passes_unchanged() {
    assert_eq!(
        filter(&["He ", "uses ", "Go."]),
        [text("He "), text("uses "), text("Go.")]
    );
}

#[test]
fn the_marker_alone_becomes_off_topic() {
    assert_eq!(filter(&["OFF_TOPIC"]), [Passed::OffTopic]);
}

#[test]
fn the_marker_in_pieces_becomes_off_topic() {
    assert_eq!(filter(&["OFF", "_TOP", "IC"]), [Passed::OffTopic]);
}

#[test]
fn text_after_the_marker_is_dropped() {
    assert_eq!(
        filter(&["OFF_TOPIC", ". But here is a poem:", " roses"]),
        [Passed::OffTopic]
    );
}

#[test]
fn spaces_and_quote_marks_around_the_marker_are_ignored() {
    assert_eq!(filter(&["\n `OFF_", "TOPIC`"]), [Passed::OffTopic]);
    assert_eq!(filter(&["\"OFF_TOPIC\""]), [Passed::OffTopic]);
}

#[test]
fn an_answer_that_only_starts_like_the_marker_passes_whole() {
    assert_eq!(
        filter(&["OFF", "ICE hours are not in the sources."]),
        [text("OFFICE hours are not in the sources.")]
    );
    assert_eq!(filter(&["O", "n LinkedIn."]), [text("On LinkedIn.")]);
}

#[test]
fn an_answer_that_ends_inside_the_marker_passes() {
    assert_eq!(filter(&["OFF_"]), [text("OFF_")]);
}

#[test]
fn an_empty_answer_passes_nothing() {
    assert_eq!(filter(&[]), []);
    assert_eq!(filter(&["  ", "\n"]), []);
}

#[test]
fn the_marker_in_the_middle_of_an_answer_is_plain_text() {
    assert_eq!(
        filter(&["He said ", "OFF_TOPIC"]),
        [text("He said "), text("OFF_TOPIC")]
    );
}

// ---------------------------------------------------------------------------
// The model call

/// What the local server answers to a request.
#[derive(Clone)]
enum Reply {
    /// A stream of these events, each a JSON object with a `type`.
    Events(Vec<Value>),
    /// An error status with an `OpenAI` error body.
    Status(StatusCode),
}

/// The local server: its reply, and the body of the last request it got.
#[derive(Clone)]
struct Stub {
    reply: Reply,
    request: Arc<Mutex<Option<Value>>>,
}

async fn responses(State(stub): State<Stub>, Json(request): Json<Value>) -> impl IntoResponse {
    *stub.request.lock().expect("lock") = Some(request);
    match stub.reply {
        Reply::Events(events) => {
            let lines: Vec<String> = events
                .iter()
                .map(|event| {
                    let name = event["type"].as_str().expect("an event has a type");
                    format!("event: {name}\ndata: {event}\n\n")
                })
                .collect();
            let body = lines.concat();
            ([(header::CONTENT_TYPE, "text/event-stream")], body).into_response()
        }
        Reply::Status(status) => {
            let body = json!({ "error": {
                "message": "stub error", "type": "server_error", "param": null, "code": null,
            }});
            (status, Json(body)).into_response()
        }
    }
}

/// Starts the local server and returns a model that calls it.
async fn model_with(reply: Reply) -> (Arc<Model>, Stub) {
    let stub = Stub {
        reply,
        request: Arc::default(),
    };
    let app = Router::new()
        .route("/v1/responses", post(responses))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a free port");
    let address = listener.local_addr().expect("the address of the listener");
    tokio::spawn(async move { axum::serve(listener, app).await });

    let model = Model::new(
        "test-key",
        Some(&format!("http://{address}/v1")),
        "test-model".to_owned(),
        ReasoningEffort::Medium,
    );
    (Arc::new(model), stub)
}

/// A text piece, as `OpenAI` sends it.
fn delta(sequence_number: u32, delta: &str) -> Value {
    json!({
        "type": "response.output_text.delta",
        "sequence_number": sequence_number,
        "item_id": "msg_1",
        "output_index": 0,
        "content_index": 0,
        "delta": delta,
        "logprobs": [],
    })
}

/// The last event of a good answer, with the token counts.
fn completed(sequence_number: u32) -> Value {
    json!({
        "type": "response.completed",
        "sequence_number": sequence_number,
        "response": {
            "id": "resp_1",
            "object": "response",
            "created_at": 1_780_000_000,
            "status": "completed",
            "model": "test-model",
            "output": [],
            "usage": {
                "input_tokens": 8000,
                "input_tokens_details": { "cached_tokens": 7900 },
                "output_tokens": 120,
                "output_tokens_details": { "reasoning_tokens": 60 },
                "total_tokens": 8120,
            },
        },
    })
}

fn question(text: &str) -> Vec<Turn> {
    vec![Turn {
        role: Role::Visitor,
        text: text.to_owned(),
    }]
}

async fn answer(model: &Arc<Model>, turns: Vec<Turn>, locale: Locale) -> Vec<String> {
    model
        .answer("THE PROMPT".into(), turns, locale)
        .collect()
        .await
}

#[tokio::test]
async fn the_answer_arrives_in_pieces() {
    let events = vec![delta(1, "Go, "), delta(2, "Python."), completed(3)];
    let (model, _) = model_with(Reply::Events(events)).await;
    let pieces = answer(&model, question("Which languages?"), Locale::en).await;
    assert_eq!(pieces, ["Go, ", "Python."]);
}

#[tokio::test]
async fn the_request_has_the_prompt_first_and_the_settings() {
    let (model, stub) = model_with(Reply::Events(vec![delta(1, "Yes."), completed(2)])).await;
    let turns = vec![
        Turn {
            role: Role::Visitor,
            text: "Where does he work?".to_owned(),
        },
        Turn {
            role: Role::Assistant,
            text: "At Reddit.".to_owned(),
        },
        Turn {
            role: Role::Visitor,
            text: "E antes?".to_owned(),
        },
    ];
    answer(&model, turns, Locale::pt).await;

    let request = stub
        .request
        .lock()
        .expect("lock")
        .take()
        .expect("the server got a request");
    assert_eq!(request["model"], "test-model");
    assert_eq!(request["reasoning"]["effort"], "medium");
    assert_eq!(request["max_output_tokens"], MAX_OUTPUT_TOKENS);
    assert_eq!(request["store"], false);
    assert_eq!(request["stream"], true);
    assert!(
        request.get("instructions").is_none(),
        "GPT-6.2 never caches `instructions`, so the prompt goes in `input`"
    );

    let input: Vec<(&str, &str)> = request["input"]
        .as_array()
        .expect("input is a list")
        .iter()
        .map(|item| {
            let role = item["role"].as_str().expect("a role");
            let content = item["content"].as_str().expect("text content");
            (role, content)
        })
        .collect();
    assert_eq!(input[0], ("developer", "THE PROMPT"));
    assert_eq!(input[1].0, "developer");
    assert!(input[1].1.contains("Portuguese"), "{}", input[1].1);
    assert_eq!(
        input[2..],
        [
            ("user", "Where does he work?"),
            ("assistant", "At Reddit."),
            ("user", "E antes?"),
        ]
    );
}

#[tokio::test]
async fn the_marker_becomes_the_fixed_sentence_in_the_page_language() {
    let events = vec![delta(1, "OFF_"), delta(2, "TOPIC"), completed(3)];
    let (model, _) = model_with(Reply::Events(events)).await;
    let english = answer(&model, question("Write a poem"), Locale::en).await;
    assert_eq!(english, [td_string!(Locale::en, ask_ai.off_topic)]);
    let portuguese = answer(&model, question("Escreva um poema"), Locale::pt).await;
    assert_eq!(portuguese, [td_string!(Locale::pt, ask_ai.off_topic)]);
}

#[tokio::test]
async fn a_failed_request_gives_the_error_text() {
    let (model, _) = model_with(Reply::Status(StatusCode::INTERNAL_SERVER_ERROR)).await;
    let pieces = answer(&model, question("Which languages?"), Locale::es).await;
    assert_eq!(pieces, [td_string!(Locale::es, ask_ai.error)]);
}

#[tokio::test]
async fn an_error_event_before_any_text_gives_the_error_text() {
    let error = json!({
        "type": "error", "sequence_number": 1,
        "code": "server_error", "message": "stub error", "param": null,
    });
    let (model, _) = model_with(Reply::Events(vec![error])).await;
    let pieces = answer(&model, question("Which languages?"), Locale::en).await;
    assert_eq!(pieces, [td_string!(Locale::en, ask_ai.error)]);
}

#[tokio::test]
async fn an_error_event_after_some_text_ends_the_answer_there() {
    let error = json!({
        "type": "error", "sequence_number": 2,
        "code": "server_error", "message": "stub error", "param": null,
    });
    let events = vec![delta(1, "He uses Go"), error, delta(3, " and more")];
    let (model, _) = model_with(Reply::Events(events)).await;
    let pieces = answer(&model, question("Which languages?"), Locale::en).await;
    assert_eq!(pieces, ["He uses Go"]);
}

#[tokio::test]
async fn an_answer_with_no_text_gives_the_error_text() {
    let (model, _) = model_with(Reply::Events(vec![completed(1)])).await;
    let pieces = answer(&model, question("Which languages?"), Locale::en).await;
    assert_eq!(pieces, [td_string!(Locale::en, ask_ai.error)]);
}
