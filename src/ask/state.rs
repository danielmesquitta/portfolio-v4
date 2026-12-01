//! What the Ask AI endpoint keeps between requests, and its settings.

use std::fmt;
use std::sync::Arc;

use async_openai::types::responses::ReasoningEffort;
use axum::http::HeaderName;
use leptos::logging::{log, warn};

use super::knowledge::Knowledge;
use super::limit::Limiter;
use super::openai::Model;

/// The model when `OPENAI_MODEL` is not set.
const DEFAULT_MODEL: &str = "gpt-6-luna";

/// The reasoning effort when `OPENAI_REASONING_EFFORT` is not set or not valid.
const DEFAULT_EFFORT: ReasoningEffort = ReasoningEffort::Medium;

/// The state of the Ask AI endpoint: the model, the prompt, and the limits.
///
/// `main` builds one with [`AskState::from_env`] and gives it to every server
/// function call as Leptos context. A clone is cheap and shares the same state.
#[derive(Clone)]
pub struct AskState(Arc<Inner>);

struct Inner {
    /// `None` without an API key. The endpoint then answers "not connected".
    model: Option<Arc<Model>>,
    knowledge: Arc<Knowledge>,
    limiter: Limiter,
    client_ip_header: Option<HeaderName>,
}

impl AskState {
    /// Reads the settings from the environment and loads the prompt.
    ///
    /// | Variable | Meaning |
    /// | --- | --- |
    /// | `OPENAI_API_KEY` | The key. Unset, the chat answers that it is not connected. |
    /// | `OPENAI_MODEL` | The model id. Default: `gpt-6-luna`. |
    /// | `OPENAI_REASONING_EFFORT` | `low`, `medium`, `high`, … Default: `medium`. |
    /// | `OPENAI_BASE_URL` | Another server than `OpenAI`, for tests. |
    /// | `CLIENT_IP_HEADER` | A proxy header with the visitor's address. |
    ///
    /// It also starts the task that downloads the resume now and once a day,
    /// so it must run inside a Tokio runtime.
    pub async fn from_env() -> Self {
        let knowledge = Arc::new(Knowledge::load().await);
        let model = model_from_env();
        if model.is_none() {
            log!("Ask AI: OPENAI_API_KEY is not set, so the chat is not connected");
        }
        let client_ip_header = setting("CLIENT_IP_HEADER").and_then(|name| {
            let header = HeaderName::try_from(name.as_str()).ok();
            if header.is_none() {
                warn!("Ask AI: CLIENT_IP_HEADER {name:?} is not a header name");
            }
            header
        });

        tokio::spawn(Arc::clone(&knowledge).keep_resume_current(reqwest::Client::new()));

        Self(Arc::new(Inner {
            model,
            knowledge,
            limiter: Limiter::new(),
            client_ip_header,
        }))
    }

    pub(crate) fn model(&self) -> Option<&Arc<Model>> {
        self.0.model.as_ref()
    }

    pub(crate) fn knowledge(&self) -> &Knowledge {
        &self.0.knowledge
    }

    pub(crate) fn limiter(&self) -> &Limiter {
        &self.0.limiter
    }

    /// The header that holds the visitor's address when the server runs behind
    /// a proxy. `None` means: use the address of the connection.
    pub(crate) fn client_ip_header(&self) -> Option<&HeaderName> {
        self.0.client_ip_header.as_ref()
    }
}

// Written by hand so the output can never hold the API key.
impl fmt::Debug for AskState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AskState")
            .field("connected", &self.0.model.is_some())
            .field("client_ip_header", &self.0.client_ip_header)
            .finish_non_exhaustive()
    }
}

/// The model that the `OPENAI_*` variables describe, or `None` without a key.
pub(super) fn model_from_env() -> Option<Arc<Model>> {
    let key = setting("OPENAI_API_KEY")?;
    let name = setting("OPENAI_MODEL").unwrap_or_else(|| DEFAULT_MODEL.to_owned());
    let effort = setting("OPENAI_REASONING_EFFORT").map_or(DEFAULT_EFFORT, |value| {
        parse_effort(&value).unwrap_or_else(|| {
            warn!("Ask AI: unknown OPENAI_REASONING_EFFORT {value:?}, using medium");
            DEFAULT_EFFORT
        })
    });
    let base_url = setting("OPENAI_BASE_URL");
    log!("Ask AI: model {name}, reasoning effort {effort:?}");
    Some(Arc::new(Model::new(
        &key,
        base_url.as_deref(),
        name,
        effort,
    )))
}

/// An environment variable, or `None` when it is unset or empty. `.env.example`
/// lists the optional ones with an empty value.
fn setting(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// Reads an effort name as the API writes it, such as `medium` or `xhigh`.
fn parse_effort(value: &str) -> Option<ReasoningEffort> {
    serde_json::from_value(serde_json::Value::String(value.to_lowercase())).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effort_names_are_read_as_the_api_writes_them() {
        assert_eq!(parse_effort("medium"), Some(ReasoningEffort::Medium));
        assert_eq!(parse_effort("LOW"), Some(ReasoningEffort::Low));
        assert_eq!(parse_effort("xhigh"), Some(ReasoningEffort::Xhigh));
        assert_eq!(parse_effort("fast"), None);
    }
}
