//! UI building blocks: Rust/UI components in `ui`, this site's own in `site`.

// Rust/UI components. `ui add <name>` copies them into src/components/ui and may
// overwrite them later, so lint exceptions for that code live here, not in its
// files. The files carry variants this site does not use, so `dead_code` is off.
#[expect(
    clippy::allow_attributes,
    reason = "which of these lints fire changes with the components `ui add` copies"
)]
#[allow(
    unreachable_pub,
    dead_code,
    unused_imports,
    clippy::expl_impl_clone_on_copy,
    clippy::wildcard_imports,
    reason = "`ui add` writes `pub` items, unused variants, and unused re-exports, and the `variants!` macro generates the Clone impl"
)]
pub mod ui;

// See the note in lib.rs: the #[component] props builder has `pub` methods.
#[expect(
    unreachable_pub,
    reason = "the #[component] props builder has pub methods"
)]
pub(crate) mod site;
