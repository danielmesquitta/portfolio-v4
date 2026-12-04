//! Code that only the binary runs: the dev server and the page builder.
//!
//! `lib.rs` compiles this module only with the "ssr" feature, so nothing in
//! it reaches the browser build. None of it runs in production either:
//! Cloudflare serves the files that [`export`] writes, and the Worker in
//! `worker/` answers the Ask AI chat.
//!
//! - `ask`: passes an Ask AI question on to the Worker on this machine.
//! - `export`: writes the pages as HTML files.
//! - `headers`: how long a browser may keep each file.
//! - `prompt`: the site's text and facts for the prompt of the Ask AI model,
//!   and the file that holds the prompt.

pub(crate) mod ask;
pub(crate) mod export;
mod headers;
pub(crate) mod prompt;
