//! Code that both builds use and that is not view code.
//!
//! - The logic of one view sits in a folder with the name of that view, for
//!   example `terminal/` for `src/overlays/terminal.rs`.
//! - The other modules serve several views.
//!
//! Unit tests can run this code, so `make coverage` counts it. View code is
//! in `sections/`, `overlays/`, and `components/`, and coverage leaves it
//! out. Code that only the binary runs is in `server/`.

// `#[server]` turns `ask` into a trait impl. In the browser build that impl
// has an `async` function without `.await`, and `#[server]` does not pass
// attributes on to it, so the lint is off for the module.
#[cfg_attr(
    feature = "hydrate",
    expect(
        clippy::unused_async_trait_impl,
        reason = "#[server] generates this impl"
    )
)]
pub(crate) mod ask;
pub(crate) mod cards;
pub(crate) mod count_up;
pub(crate) mod data;
pub(crate) mod layout;
pub(crate) mod locale;
pub(crate) mod nav;
pub(crate) mod not_found;
pub(crate) mod quick_menu;
pub(crate) mod terminal;
pub(crate) mod text;
pub(crate) mod today;
pub(crate) mod writing;
