//! Button styles for links and buttons.
//!
//! Rust/UI's `Button` renders an `<a>` when it gets an `href`, but that `href`
//! cannot follow the language, and it adds `aria-current` to every link. This
//! helper reuses the same variant classes on any element instead.

use tw_merge::IntoTailwindClass;

pub(crate) use crate::components::ui::button::{ButtonClass, ButtonSize, ButtonVariant};

/// The round blue button that submits a form: Send in Ask AI and Search in
/// Writing. It is 44 px, the smallest tap target on a phone. A disabled one
/// dims and ignores the pointer.
pub(crate) const ROUND_SUBMIT: &str = "inline-flex size-11 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground transition hover:bg-primary/90 active:scale-[0.96] disabled:pointer-events-none disabled:opacity-50";

/// The Rust/UI button classes for `variant` and `size`, merged with `extra`.
pub(crate) fn button_class(variant: ButtonVariant, size: ButtonSize, extra: &str) -> String {
    ButtonClass { variant, size }.with_class(extra)
}
