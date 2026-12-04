//! The request to `OpenAI`: one call to the Responses API, answered as a stream.
//!
//! This module only builds the request. The caller sends it, because the
//! Worker and a native program open connections in different ways. The
//! response body goes to [`crate::answer::Answer`].

use std::time::Duration;

use serde_json::{Value, json};

use crate::{Language, Role, Turn};

/// The model when the setting `OPENAI_MODEL` is not set.
pub const DEFAULT_MODEL: &str = "gpt-6-luna";

/// The reasoning effort when `OPENAI_REASONING_EFFORT` is not set or not valid.
pub const DEFAULT_EFFORT: &str = "low";

/// The efforts that the API accepts. More effort means a longer wait before
/// the first word.
const EFFORTS: [&str; 6] = ["none", "minimal", "low", "medium", "high", "xhigh"];

/// The address of the API when `OPENAI_BASE_URL` is not set.
const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// The most tokens one answer may use. Reasoning tokens count too, so the
/// visible answer is shorter. A higher value raises the cost of the most
/// expensive question.
pub const MAX_OUTPUT_TOKENS: u32 = 2_000;

/// How long one answer may take from the request to the last word.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// The settings of the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// The model id, such as `gpt-6-luna`.
    pub name: String,
    /// One of the efforts the API accepts, such as `low`.
    pub effort: &'static str,
}

impl Model {
    /// The model that the settings `OPENAI_MODEL` and `OPENAI_REASONING_EFFORT`
    /// describe. An unset or empty setting gives the default.
    ///
    /// # Errors
    ///
    /// Returns the effort as it was written when the API does not know it. The
    /// caller can log it and use [`Model::with_default_effort`].
    pub fn from_settings(name: Option<&str>, effort: Option<&str>) -> Result<Self, String> {
        let effort = match setting(effort) {
            None => DEFAULT_EFFORT,
            Some(written) => {
                let lower = written.to_lowercase();
                *EFFORTS
                    .iter()
                    .find(|known| **known == lower)
                    .ok_or_else(|| written.to_owned())?
            }
        };
        Ok(Self {
            name: setting(name).unwrap_or(DEFAULT_MODEL).to_owned(),
            effort,
        })
    }

    /// The model `name`, or the default model, with [`DEFAULT_EFFORT`].
    pub fn with_default_effort(name: Option<&str>) -> Self {
        Self {
            name: setting(name).unwrap_or(DEFAULT_MODEL).to_owned(),
            effort: DEFAULT_EFFORT,
        }
    }
}

/// A setting, or `None` when it is unset or only spaces.
fn setting(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// The address that takes the request. `base_url` replaces the address of
/// `OpenAI`, such as `http://127.0.0.1:4010/v1`. The tests point it at a local
/// server.
pub fn responses_url(base_url: Option<&str>) -> String {
    let base = setting(base_url).unwrap_or(DEFAULT_BASE_URL);
    format!("{}/responses", base.trim_end_matches('/'))
}

/// The body of the request, as JSON text: the prompt, a hint about the
/// language, and the conversation.
pub fn request_body(model: &Model, prompt: &str, turns: &[Turn], language: Language) -> String {
    // The prompt is a `developer` message at the very start, and it is the
    // same for every visitor. OpenAI caches a request by its start, so
    // everything that changes comes after it. The field `instructions` would
    // not do: the model never caches it.
    let mut input = vec![
        message("developer", prompt),
        message("developer", &language_hint(language)),
    ];
    input.extend(turns.iter().map(|turn| {
        let role = match turn.role {
            Role::Visitor => "user",
            Role::Assistant => "assistant",
        };
        message(role, &turn.text)
    }));

    json!({
        "model": model.name,
        "input": input,
        "reasoning": { "effort": model.effort },
        "max_output_tokens": MAX_OUTPUT_TOKENS,
        // Do not keep the conversation at OpenAI.
        "store": false,
        "stream": true,
    })
    .to_string()
}

fn message(role: &str, text: &str) -> Value {
    json!({ "type": "message", "role": role, "content": text })
}

/// Tells the model which language the visitor reads the page in. Rule 8 of the
/// prompt says to answer in the language of the question; this decides when
/// the question is too short to tell, such as "Reddit?".
fn language_hint(language: Language) -> String {
    let name = match language {
        Language::En => "English",
        Language::Pt => "Portuguese",
        Language::Es => "Spanish",
    };
    format!(
        "The visitor reads the website in {name}. \
         Use {name} when the language of the message is not clear."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_has_the_prompt_first_and_the_settings() {
        let model = Model {
            name: "test-model".to_owned(),
            effort: "medium",
        };
        let turns = [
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
        let body = request_body(&model, "THE PROMPT", &turns, Language::Pt);
        let request: Value = serde_json::from_str(&body).expect("the body is JSON");

        assert_eq!(request["model"], "test-model");
        assert_eq!(request["reasoning"]["effort"], "medium");
        assert_eq!(request["max_output_tokens"], MAX_OUTPUT_TOKENS);
        assert_eq!(request["store"], false);
        assert_eq!(request["stream"], true);
        assert!(
            request.get("instructions").is_none(),
            "the model never caches `instructions`, so the prompt goes in `input`"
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

    #[test]
    fn unset_settings_give_the_defaults() {
        let model = Model::from_settings(None, Some("  ")).expect("no effort is fine");
        assert_eq!(model.name, DEFAULT_MODEL);
        assert_eq!(model.effort, DEFAULT_EFFORT);
        assert_eq!(Model::with_default_effort(Some("")), model);
    }

    #[test]
    fn effort_names_are_read_as_the_api_writes_them() {
        let effort = |written| Model::from_settings(Some("m"), Some(written)).map(|m| m.effort);
        assert_eq!(effort("medium"), Ok("medium"));
        assert_eq!(effort(" LOW "), Ok("low"));
        assert_eq!(effort("xhigh"), Ok("xhigh"));
        assert_eq!(effort("fast"), Err("fast".to_owned()));
    }

    #[test]
    fn the_address_follows_the_base_url() {
        assert_eq!(responses_url(None), "https://api.openai.com/v1/responses");
        assert_eq!(
            responses_url(Some("")),
            "https://api.openai.com/v1/responses"
        );
        assert_eq!(
            responses_url(Some("http://127.0.0.1:4010/v1/")),
            "http://127.0.0.1:4010/v1/responses"
        );
    }
}
