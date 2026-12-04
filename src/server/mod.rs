//! Code that only the server runs.
//!
//! `lib.rs` compiles this module only with the "ssr" feature, so nothing in
//! it reaches the browser build. Code that the browser needs too, such as the
//! types of a request, belongs in `logic/`.

pub(crate) mod ask;
pub(crate) mod http;
