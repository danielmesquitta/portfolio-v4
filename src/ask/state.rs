//! What the Ask AI endpoint keeps between requests, and its settings.

use std::fmt;
use std::sync::Arc;

use async_openai::types::responses::ReasoningEffort;
use axum::http::HeaderName;
use leptos::logging::{log, warn};

use super::knowledge::Knowledge;
use super::limit::{Limiter, MemoryLimiter, RedisLimiter};
use super::openai::Model;

/// The model when `OPENAI_MODEL` is not set.
const DEFAULT_MODEL: &str = "gpt-6-luna";

/// The reasoning effort when `OPENAI_REASONING_EFFORT` is not set or not valid.
const DEFAULT_EFFORT: ReasoningEffort = ReasoningEffort::Low;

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
    /// | `REDIS_URL` | A Redis store that counts the questions for all servers. Unset, each server counts in memory. |
    /// | `ASK_LIMIT_SECRET` | The key of the hash that hides addresses in that store. Needed with `REDIS_URL`. |
    ///
    /// It also starts the task that downloads the resume now and once a day,
    /// so it must run inside a Tokio runtime.
    ///
    /// # Errors
    ///
    /// Returns an error when `REDIS_URL` is set and is not the address of a
    /// Redis store, or when it is set and `ASK_LIMIT_SECRET` is not. The
    /// server must then not start: it would count the questions in the wrong
    /// place. A store that is only down is not an error here.
    pub async fn from_env() -> Result<Self, AskConfigError> {
        // First, because it can fail: a wrong setting should stop the start
        // before the server does any other work.
        let limiter = limiter_from_env()?;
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

        Ok(Self(Arc::new(Inner {
            model,
            knowledge,
            limiter,
            client_ip_header,
        })))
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
            .field("limiter", &self.0.limiter)
            .field("client_ip_header", &self.0.client_ip_header)
            .finish_non_exhaustive()
    }
}

/// Why the Ask AI settings are not usable.
#[derive(Debug)]
pub struct AskConfigError(Problem);

#[derive(Debug)]
enum Problem {
    /// `REDIS_URL` is set, but `ASK_LIMIT_SECRET` is not.
    NoLimitSecret,
    /// `REDIS_URL` is not the address of a Redis store.
    RedisUrl(redis::RedisError),
}

impl fmt::Display for AskConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Problem::NoLimitSecret => {
                f.write_str("REDIS_URL is set, so ASK_LIMIT_SECRET must be set too")
            }
            // The error of the Redis client never holds the address, which
            // has the password in it.
            Problem::RedisUrl(error) => {
                write!(f, "REDIS_URL is not the address of a Redis store: {error}")
            }
        }
    }
}

impl std::error::Error for AskConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.0 {
            Problem::NoLimitSecret => None,
            Problem::RedisUrl(error) => Some(error),
        }
    }
}

/// The limiter that `REDIS_URL` and `ASK_LIMIT_SECRET` describe: the shared
/// store when `REDIS_URL` is set, else the memory of this server.
fn limiter_from_env() -> Result<Limiter, AskConfigError> {
    limiter_from(
        setting("REDIS_URL").as_deref(),
        setting("ASK_LIMIT_SECRET").as_deref(),
    )
}

fn limiter_from(url: Option<&str>, secret: Option<&str>) -> Result<Limiter, AskConfigError> {
    let Some(url) = url else {
        log!("Ask AI: REDIS_URL is not set, so this server counts the questions in memory");
        return Ok(Limiter::Memory(MemoryLimiter::new()));
    };
    let secret = secret.ok_or(AskConfigError(Problem::NoLimitSecret))?;
    let limiter =
        RedisLimiter::new(url, secret).map_err(|error| AskConfigError(Problem::RedisUrl(error)))?;
    log!("Ask AI: the questions are counted in the Redis store");
    Ok(Limiter::Redis(limiter))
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

    #[tokio::test]
    async fn the_limiter_follows_the_settings() {
        let memory = limiter_from(None, Some("a secret")).expect("no store is fine");
        assert!(matches!(memory, Limiter::Memory(_)), "{memory:?}");

        let url = "redis://127.0.0.1:6379";
        let redis = limiter_from(Some(url), Some("a secret")).expect("both are set");
        assert!(matches!(redis, Limiter::Redis(_)), "{redis:?}");

        let no_secret = limiter_from(Some(url), None).expect_err("the secret is missing");
        assert!(
            no_secret.to_string().contains("ASK_LIMIT_SECRET"),
            "{no_secret}"
        );

        // The password must not reach the error, because the server prints it.
        let not_a_store = "https://user:hunter2@example.com";
        let wrong = limiter_from(Some(not_a_store), Some("a secret"))
            .expect_err("an https address is not a Redis store");
        assert!(wrong.to_string().contains("REDIS_URL"), "{wrong}");
        assert!(
            !format!("{wrong} {wrong:?}").contains("hunter2"),
            "{wrong:?}"
        );
    }

    #[test]
    fn effort_names_are_read_as_the_api_writes_them() {
        assert_eq!(parse_effort("medium"), Some(ReasoningEffort::Medium));
        assert_eq!(parse_effort("LOW"), Some(ReasoningEffort::Low));
        assert_eq!(parse_effort("xhigh"), Some(ReasoningEffort::Xhigh));
        assert_eq!(parse_effort("fast"), None);
    }
}
