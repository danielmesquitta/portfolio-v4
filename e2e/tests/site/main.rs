//! Browser tests for the whole site.
//!
//! Run them with `make e2e`, which builds the site and serves it with
//! `wrangler dev` first: the exported pages and the Ask AI Worker, as on
//! Cloudflare.
//!
//! Most tests run once per [`e2e::Device`]. A test that only makes sense on one
//! device has only that case. The tests use only Playwright's own calls
//! (locators, assertions, boxes, the mouse and the keyboard, routes, and HTTP
//! requests), and run no JavaScript of their own in the page.

mod ask_ai;
mod files;
mod languages;
mod layout;
mod navigation;
mod no_javascript;
mod not_found;
mod overlays;

/// The first principle of "How I think": far below the first window on both
/// devices, so it waits for the reader.
const PRINCIPLE: &str = "section[aria-labelledby=principles-heading] li";
