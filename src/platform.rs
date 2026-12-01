//! Which keyboard the visitor most likely has, for the shortcut hint in the
//! navigation: the quick menu opens with ⌘K on Apple devices and with Ctrl+K on
//! the others.
//!
//! The server reads the `User-Agent` header of the request. The browser reuses
//! the server's answer (see `App`), so both render the same hint.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Platform {
    /// macOS, iOS, or iPadOS: the Command key.
    Apple,
    /// Windows, Linux, Android, and anything unknown: the Control key.
    Other,
}

impl Platform {
    /// Reads the platform from a `User-Agent` text.
    pub(crate) fn from_user_agent(user_agent: &str) -> Self {
        // Every Apple browser names one of these. "Macintosh" also covers an
        // iPad that asks for desktop sites.
        let apple = ["Macintosh", "Mac OS X", "iPhone", "iPad", "iPod"];
        if apple.iter().any(|name| user_agent.contains(name)) {
            Self::Apple
        } else {
            Self::Other
        }
    }

    /// The platform of the visitor, from the request that the server renders.
    /// A request without the header counts as [`Platform::Other`].
    #[cfg(feature = "ssr")]
    pub(crate) fn detect() -> Self {
        use axum::http::header::USER_AGENT;
        use axum::http::request::Parts;
        use leptos::prelude::use_context;

        use_context::<Parts>()
            .and_then(|request| {
                let user_agent = request.headers.get(USER_AGENT)?.to_str().ok()?;
                Some(Self::from_user_agent(user_agent))
            })
            .unwrap_or(Self::Other)
    }

    /// The platform of the visitor, from the browser. The browser only gets
    /// here when it cannot read the answer that the server sent.
    #[cfg(not(feature = "ssr"))]
    pub(crate) fn detect() -> Self {
        leptos::prelude::window()
            .navigator()
            .user_agent()
            .map_or(Self::Other, |user_agent| Self::from_user_agent(&user_agent))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_devices_have_the_command_key() {
        for user_agent in [
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1",
            "Mozilla/5.0 (iPad; CPU OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1",
        ] {
            assert_eq!(
                Platform::from_user_agent(user_agent),
                Platform::Apple,
                "{user_agent}"
            );
        }
    }

    #[test]
    fn other_devices_have_the_control_key() {
        for user_agent in [
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0",
            "Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
            "",
        ] {
            assert_eq!(
                Platform::from_user_agent(user_agent),
                Platform::Other,
                "{user_agent}"
            );
        }
    }
}
