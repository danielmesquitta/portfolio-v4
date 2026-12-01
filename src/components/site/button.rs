//! Button styles for links and buttons.
//!
//! Rust/UI's `Button` renders an `<a>` when it gets an `href`, but that `href`
//! cannot follow the language, and it adds `aria-current` to every link. This
//! helper reuses the same variant classes on any element instead.

use tw_merge::IntoTailwindClass;

pub(crate) use crate::components::ui::button::{ButtonClass, ButtonSize, ButtonVariant};

/// The Rust/UI button classes for `variant` and `size`, merged with `extra`.
pub(crate) fn button_class(variant: ButtonVariant, size: ButtonSize, extra: &str) -> String {
    ButtonClass { variant, size }.with_class(extra)
}
