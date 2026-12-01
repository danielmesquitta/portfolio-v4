//! The scroll reveal: an element plays its entrance once, when it first
//! scrolls into view.
//!
//! This module only marks the element. The animations are CSS, keyed on the
//! `data-reveal` attribute (see "Scroll reveals" in style/tailwind.css).

use leptos::prelude::*;
use leptos::web_sys;
use leptos_use::{UseIntersectionObserverOptions, use_intersection_observer_with_options};

/// The attribute that the CSS reads.
const ATTRIBUTE: &str = "data-reveal";

/// The element was in view, or above the window, when the page became
/// interactive. The reader has seen it already, so it does not animate.
const SEEN: &str = "seen";
/// The element waits below the window. CSS hides it.
const OUT: &str = "out";
/// The element has entered the window. CSS plays its entrance.
const IN: &str = "in";

/// The element enters when it is this far above the bottom edge of the
/// window, so the reader sees the whole animation and not only its end.
const BOTTOM_MARGIN: &str = "0px 0px -10% 0px";

/// A directive: `<li use:reveal class="rise">`.
///
/// The element itself, or its children, carry the class that says how to
/// enter: `rise`, `zoom`, `rule-draw`, `grid-line`, or `line-inner`.
///
/// It runs in the browser only. The server never sets the attribute, so a page
/// without JavaScript shows every element.
pub(crate) fn reveal(element: web_sys::Element) {
    let window_height = window()
        .inner_height()
        .ok()
        .and_then(|height| height.as_f64());
    let below_window =
        window_height.is_some_and(|height| element.get_bounding_client_rect().top() >= height);
    if !below_window {
        mark(&element, SEEN);
        return;
    }

    mark(&element, OUT);
    let target = element.clone();
    use_intersection_observer_with_options(
        element,
        move |entries, observer| {
            if entries
                .iter()
                .any(web_sys::IntersectionObserverEntry::is_intersecting)
            {
                mark(&target, IN);
                // Once is enough: the entrance never plays again.
                observer.disconnect();
            }
        },
        UseIntersectionObserverOptions::default().root_margin(BOTTOM_MARGIN.to_string()),
    );
}

fn mark(element: &web_sys::Element, state: &str) {
    // Fails only for an invalid attribute name, and this name is valid.
    let _ = element.set_attribute(ATTRIBUTE, state);
}
