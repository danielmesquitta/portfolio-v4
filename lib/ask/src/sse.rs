//! Reads the event stream of the `OpenAI` Responses API.
//!
//! `OpenAI` answers a streaming request with server-sent events (SSE): blocks
//! of text lines, each block ended by an empty line. The line that starts
//! with `data:` holds one JSON object with a `type`. The bytes arrive in
//! pieces of any size, so a block can end in the middle of a piece.

use serde::Deserialize;

/// The most bytes the decoder keeps while it waits for the end of a block. A
/// real event is far smaller. The cap stops a broken stream from filling the
/// memory.
const MAX_BLOCK_BYTES: usize = 1024 * 1024;

/// The token counts of one answer, for the log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Usage {
    /// Tokens of the request: the prompt and the conversation.
    pub input_tokens: u64,
    /// The input tokens that `OpenAI` read from its cache, at a lower price.
    pub cached_tokens: u64,
    /// Tokens of the answer, with the reasoning.
    pub output_tokens: u64,
    /// The output tokens that the model used to reason.
    pub reasoning_tokens: u64,
}

/// One event that matters to the answer. Every other event is skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// A piece of the answer text.
    Text(String),
    /// The answer is complete.
    Completed(Option<Usage>),
    /// The answer reached the token limit, or a content filter cut it.
    Incomplete,
    /// The model reported that the response failed.
    Failed,
    /// The model reported an error, or the stream is not readable.
    Error(String),
}

/// Turns the bytes of the stream into events.
#[derive(Debug, Default)]
pub(crate) struct Decoder {
    /// The bytes of the block that has not ended yet.
    pending: Vec<u8>,
}

impl Decoder {
    /// Takes the next bytes of the stream and returns the events that are
    /// complete now.
    pub(crate) fn push(&mut self, bytes: &[u8]) -> Vec<Event> {
        self.pending.extend_from_slice(bytes);
        let mut events = Vec::new();
        while let Some((block_end, next_start)) = block_boundary(&self.pending) {
            let event = read_block(&self.pending[..block_end]);
            self.pending.drain(..next_start);
            events.extend(event);
        }
        if self.pending.len() > MAX_BLOCK_BYTES {
            self.pending.clear();
            events.push(Event::Error("an event is too large".to_owned()));
        }
        events
    }
}

/// Finds the first empty line. Returns where the block before it ends and
/// where the next block starts. A line ends with `\n` or `\r\n`.
fn block_boundary(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut line_start = 0;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte != b'\n' {
            continue;
        }
        let line = &bytes[line_start..index];
        if line.is_empty() || line == b"\r" {
            return Some((line_start, index + 1));
        }
        line_start = index + 1;
    }
    None
}

/// The fields of an event that the decoder reads. An event has many more, and
/// the parser skips those without storing them.
#[derive(Deserialize)]
struct Wire {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    delta: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    response: Option<WireResponse>,
}

#[derive(Deserialize)]
struct WireResponse {
    #[serde(default)]
    usage: Option<WireUsage>,
}

#[derive(Deserialize)]
struct WireUsage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    input_tokens_details: WireInputDetails,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    output_tokens_details: WireOutputDetails,
}

#[derive(Default, Deserialize)]
struct WireInputDetails {
    #[serde(default)]
    cached_tokens: u64,
}

#[derive(Default, Deserialize)]
struct WireOutputDetails {
    #[serde(default)]
    reasoning_tokens: u64,
}

/// Reads one block. `None` for a block with no data, or with an event that
/// does not matter to the answer.
fn read_block(block: &[u8]) -> Option<Event> {
    let Ok(block) = std::str::from_utf8(block) else {
        return Some(Event::Error("an event is not UTF-8 text".to_owned()));
    };
    // The JSON of an event is on one `data:` line. The standard allows more
    // lines, joined by line breaks, so read them all.
    let data: Vec<&str> = block
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(|data| data.strip_prefix(' ').unwrap_or(data))
        .collect();
    let data = data.join("\n");
    // Other servers that speak this API end the stream with this line.
    if data.is_empty() || data == "[DONE]" {
        return None;
    }
    let wire: Wire = match serde_json::from_str(&data) {
        Ok(wire) => wire,
        Err(error) => return Some(Event::Error(format!("an event is not readable: {error}"))),
    };
    match wire.kind.as_str() {
        "response.output_text.delta" => wire.delta.map(Event::Text),
        "response.completed" => {
            let usage = wire.response.and_then(|response| response.usage);
            Some(Event::Completed(usage.map(|usage| Usage {
                input_tokens: usage.input_tokens,
                cached_tokens: usage.input_tokens_details.cached_tokens,
                output_tokens: usage.output_tokens,
                reasoning_tokens: usage.output_tokens_details.reasoning_tokens,
            })))
        }
        "response.incomplete" => Some(Event::Incomplete),
        "response.failed" => Some(Event::Failed),
        "error" => Some(Event::Error(wire.message.unwrap_or_default())),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fmt::Write as _;

    use serde_json::{Value, json};

    use super::*;

    /// A text piece, as `OpenAI` sends it.
    pub(crate) fn delta(sequence_number: u32, delta: &str) -> Value {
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
    pub(crate) fn completed(sequence_number: u32) -> Value {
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

    /// An error that the model reports inside the stream.
    pub(crate) fn error(sequence_number: u32) -> Value {
        json!({
            "type": "error", "sequence_number": sequence_number,
            "code": "server_error", "message": "stub error", "param": null,
        })
    }

    /// The events as the bytes of a stream, the way `OpenAI` writes them.
    pub(crate) fn stream(events: &[Value]) -> Vec<u8> {
        let mut text = String::new();
        for event in events {
            let name = event["type"].as_str().expect("an event has a type");
            write!(text, "event: {name}\ndata: {event}\n\n").expect("a String takes any text");
        }
        text.into_bytes()
    }

    fn text(text: &str) -> Event {
        Event::Text(text.to_owned())
    }

    const USAGE: Usage = Usage {
        input_tokens: 8000,
        cached_tokens: 7900,
        output_tokens: 120,
        reasoning_tokens: 60,
    };

    #[test]
    fn a_whole_stream_gives_its_events_in_order() {
        let bytes = stream(&[delta(1, "Go, "), delta(2, "Python."), completed(3)]);
        let events = Decoder::default().push(&bytes);
        assert_eq!(
            events,
            [text("Go, "), text("Python."), Event::Completed(Some(USAGE))]
        );
    }

    #[test]
    fn the_events_are_the_same_for_pieces_of_any_size() {
        // "ç" and "…" are more than one byte, so some pieces end inside a
        // character.
        let bytes = stream(&[delta(1, "Olá, "), delta(2, "começou…"), completed(3)]);
        let whole = Decoder::default().push(&bytes);
        for size in 1..=64 {
            let mut decoder = Decoder::default();
            let events: Vec<Event> = bytes
                .chunks(size)
                .flat_map(|piece| decoder.push(piece))
                .collect();
            assert_eq!(events, whole, "pieces of {size} bytes");
        }
    }

    #[test]
    fn events_that_do_not_matter_are_skipped() {
        let created = json!({ "type": "response.created", "response": { "id": "resp_1" } });
        let reasoning = json!({ "type": "response.reasoning_summary_text.delta", "delta": "Hm" });
        let events = Decoder::default().push(&stream(&[created, reasoning, delta(3, "Yes.")]));
        assert_eq!(events, [text("Yes.")]);
    }

    #[test]
    fn the_end_states_of_a_response_are_events() {
        let incomplete = json!({ "type": "response.incomplete", "response": {} });
        let failed = json!({ "type": "response.failed", "response": {} });
        let events = Decoder::default().push(&stream(&[incomplete, failed, error(3)]));
        assert_eq!(
            events,
            [
                Event::Incomplete,
                Event::Failed,
                Event::Error("stub error".to_owned())
            ]
        );
    }

    #[test]
    fn a_completed_event_without_counts_is_still_the_end() {
        let bare = json!({ "type": "response.completed", "response": { "id": "resp_1" } });
        let events = Decoder::default().push(&stream(&[bare]));
        assert_eq!(events, [Event::Completed(None)]);
    }

    #[test]
    fn windows_line_ends_and_comment_lines_are_read() {
        let bytes = b": keep-alive\r\n\r\nevent: x\r\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"Hi\"}\r\n\r\ndata: [DONE]\r\n\r\n";
        assert_eq!(Decoder::default().push(bytes), [text("Hi")]);
    }

    #[test]
    fn an_event_that_is_not_json_is_an_error() {
        let events = Decoder::default().push(b"data: {not json}\n\n");
        assert!(matches!(events.as_slice(), [Event::Error(_)]), "{events:?}");
        let events = Decoder::default().push(b"data: \xff\xfe\n\n");
        assert!(matches!(events.as_slice(), [Event::Error(_)]), "{events:?}");
    }

    #[test]
    fn a_block_that_never_ends_is_an_error() {
        let mut decoder = Decoder::default();
        let piece = vec![b'a'; MAX_BLOCK_BYTES / 2 + 1];
        assert_eq!(decoder.push(&piece), []);
        let events = decoder.push(&piece);
        assert!(matches!(events.as_slice(), [Event::Error(_)]), "{events:?}");
    }
}
