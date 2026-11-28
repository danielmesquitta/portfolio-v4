//! Portfolio site built with Leptos.
//!
//! The server binary and the browser WebAssembly build both use this library.

pub mod app;
// Rust/UI components. `ui add <name>` copies them into src/components and may
// overwrite them later, so lint exceptions for that code go here, not in its files.
#[expect(
    unreachable_pub,
    clippy::expl_impl_clone_on_copy,
    reason = "`ui add` writes `pub mod` lines, and the `variants!` macro generates the Clone impl"
)]
mod components;

/// Makes the server-rendered page interactive. The browser calls this once the
/// WebAssembly file has loaded.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    // Print Rust panics to the browser console instead of failing silently.
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
}
