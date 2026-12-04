//! The Ask AI endpoint of the dev server.
//!
//! The Cloudflare Worker in `worker/` answers the questions. On Cloudflare
//! the browser reaches it directly. On a developer machine the browser talks
//! to this server, so [`forward`] passes each question on to a Worker that
//! runs on the same machine and passes its answer back. `make dev` starts
//! both. There is one implementation of the chat, and `make dev` uses it too.

use std::sync::OnceLock;

use ask::text::Fixed;
use ask::{Language, Question, Turn};
use futures::{Stream, StreamExt};
use leptos::logging::warn;
use leptos::prelude::ServerFnError;
use leptos::server_fn::codec::TextStream;

/// Where the Worker of `make dev` listens (`WORKER_PORT` in `worker/dev.sh`).
/// The setting `ASK_WORKER_URL` replaces it.
const DEFAULT_WORKER_URL: &str = "http://127.0.0.1:8787";

/// The address of the Ask AI endpoint of the Worker at `base`.
fn ask_url(base: Option<&str>) -> String {
    let base = base
        .map(str::trim)
        .filter(|base| !base.is_empty())
        .unwrap_or(DEFAULT_WORKER_URL);
    format!("{}/api/ask", base.trim_end_matches('/'))
}

/// Sends the conversation to the local Worker and returns its answer as a
/// stream of text pieces.
///
/// Without a Worker, the answer is the fixed "not connected" sentence, so the
/// rest of the site works on a machine that cannot run the Worker.
///
/// # Errors
///
/// Returns an error when the Worker refuses the conversation.
pub(crate) async fn forward(
    turns: Vec<Turn>,
    locale: Language,
) -> Result<TextStream, ServerFnError> {
    // One client for all questions: it keeps the connection to the Worker.
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(reqwest::Client::new);

    let url = ask_url(std::env::var("ASK_WORKER_URL").ok().as_deref());
    let question = Question { turns, locale };
    let response = match client.post(&url).json(&question).send().await {
        Ok(response) => response,
        Err(error) => {
            warn!(
                "Ask AI: no Worker at {url} ({error}). `make dev` starts one, and so does \
                 `make worker-dev`."
            );
            let text = Fixed::NotConnected.text(locale).to_owned();
            return Ok(TextStream::new(futures::stream::once(async { Ok(text) })));
        }
    };
    let status = response.status();
    if !status.is_success() {
        return Err(ServerFnError::new(format!(
            "the Worker answered with status {status}"
        )));
    }
    let bytes = response
        .bytes_stream()
        .map(|piece| piece.map(|bytes| bytes.to_vec()));
    Ok(TextStream::new(text_pieces(bytes).map(Ok)))
}

/// Turns the pieces of a body into pieces of text.
///
/// A piece can end inside a character: "ã" is two bytes, and the network may
/// split them. The bytes of a half character wait for the next piece. The
/// stream ends at the first error, so an answer that breaks stops where it is.
fn text_pieces<E>(
    bytes: impl Stream<Item = Result<Vec<u8>, E>> + Send + 'static,
) -> impl Stream<Item = String> + Send + 'static {
    let state = (Box::pin(bytes), Vec::new());
    futures::stream::unfold(state, |(mut bytes, mut pending)| async move {
        loop {
            match bytes.next().await {
                Some(Ok(piece)) => {
                    pending.extend_from_slice(&piece);
                    let text = take_text(&mut pending);
                    if !text.is_empty() {
                        return Some((text, (bytes, pending)));
                    }
                }
                Some(Err(_)) | None => return None,
            }
        }
    })
}

/// Removes the longest start of `pending` that is whole characters and
/// returns it as text. Bytes that can never become text are replaced by "�".
fn take_text(pending: &mut Vec<u8>) -> String {
    let whole = match std::str::from_utf8(pending) {
        // The text only stops too early: keep the half character for later.
        Err(error) if error.error_len().is_none() => error.valid_up_to(),
        Ok(_) | Err(_) => pending.len(),
    };
    let text = String::from_utf8_lossy(&pending[..whole]).into_owned();
    pending.drain(..whole);
    text
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use super::*;

    async fn collect(pieces: Vec<Result<Vec<u8>, &'static str>>) -> Vec<String> {
        text_pieces(futures::stream::iter(pieces)).collect().await
    }

    #[test]
    fn the_address_follows_the_setting() {
        assert_eq!(ask_url(None), "http://127.0.0.1:8787/api/ask");
        assert_eq!(ask_url(Some(" ")), "http://127.0.0.1:8787/api/ask");
        assert_eq!(
            ask_url(Some("http://127.0.0.1:9000/")),
            "http://127.0.0.1:9000/api/ask"
        );
    }

    #[tokio::test]
    async fn whole_pieces_pass_as_they_are() {
        let pieces = vec![Ok(b"Go, ".to_vec()), Ok(b"Python.".to_vec())];
        assert_eq!(collect(pieces).await, ["Go, ", "Python."]);
    }

    #[tokio::test]
    async fn a_character_split_over_two_pieces_stays_whole() {
        let bytes = "São Paulo".as_bytes();
        // "ã" is the bytes at 1 and 2.
        let pieces = vec![Ok(bytes[..2].to_vec()), Ok(bytes[2..].to_vec())];
        assert_eq!(collect(pieces).await, ["S", "ão Paulo"]);
    }

    #[tokio::test]
    async fn every_split_of_a_text_gives_the_same_text() {
        let text = "Olá… ¿qué tal? 👋";
        let bytes = text.as_bytes();
        for size in 1..bytes.len() {
            let pieces: Vec<Result<Vec<u8>, Infallible>> =
                bytes.chunks(size).map(|piece| Ok(piece.to_vec())).collect();
            let joined: String = text_pieces(futures::stream::iter(pieces))
                .collect::<Vec<String>>()
                .await
                .concat();
            assert_eq!(joined, text, "pieces of {size} bytes");
        }
    }

    #[tokio::test]
    async fn an_error_ends_the_text_where_it_is() {
        let pieces = vec![
            Ok(b"He uses Go".to_vec()),
            Err("broken"),
            Ok(b" and".to_vec()),
        ];
        assert_eq!(collect(pieces).await, ["He uses Go"]);
    }

    #[tokio::test]
    async fn bytes_that_are_not_text_become_a_mark() {
        let pieces = vec![Ok(vec![b'a', 0xff, b'b'])];
        assert_eq!(collect(pieces).await, ["a\u{fffd}b"]);
    }
}
