//! The frame every home page section shares: ground color, grid lines, padding.

use leptos::html;
use leptos::prelude::*;
use leptos_use::{UseIntersectionObserverOptions, use_intersection_observer_with_options};
use tw_merge::tw_merge;

use super::reveal::reveal;
use crate::logic::layout::lines::split_lines;

/// The ground of a section. Paper flips the color tokens to the white set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ground {
    #[default]
    Dark,
    Paper,
}

/// The id of the section in view, which the navigation shows as active.
///
/// The home page provides it. Each `Section` with an id reports itself when it
/// crosses the middle of the window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ActiveSection(pub(crate) RwSignal<Option<&'static str>>);

/// The `rel` attribute of a link to a section of the home page, such as
/// `/#work`. Call it while the component is built, not in an event handler.
///
/// On the home page the link needs none: the router scrolls to the section.
/// On another page the router would put the home page in place of that page
/// and not scroll to the section. `external` tells the router to leave the
/// link alone. The browser then loads the home page, and scrolls.
pub(crate) fn section_link_rel() -> Option<&'static str> {
    use_context::<ActiveSection>().is_none().then_some(EXTERNAL)
}

/// The `rel` value of a link that the router must not handle.
pub(crate) const EXTERNAL: &str = "external";

/// One full-width section of the home page.
///
/// `class` styles the inner column. It merges with the default padding and gap,
/// so a section can change either.
#[component]
pub(crate) fn Section(
    #[prop(optional)] id: Option<&'static str>,
    #[prop(optional)] ground: Ground,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] labelledby: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<html::Section>::new();

    if let (Some(id), Some(active)) = (id, use_context::<ActiveSection>()) {
        // A thin band in the middle of the window: the section that covers it
        // is the one the reader is looking at.
        use_intersection_observer_with_options(
            node,
            move |entries, _| {
                if entries
                    .iter()
                    .any(leptos::web_sys::IntersectionObserverEntry::is_intersecting)
                {
                    active.0.set(Some(id));
                }
            },
            UseIntersectionObserverOptions::default().root_margin("-45% 0px -50% 0px".to_string()),
        );
    }

    let ground_class = match ground {
        Ground::Dark => "",
        Ground::Paper => "ground-paper",
    };

    view! {
        <section
            id=id
            node_ref=node
            aria-labelledby=labelledby
            class=format!("relative bg-background text-foreground {ground_class}")
        >
            <GridLines />
            <div class=tw_merge!(
                "relative mx-auto flex w-full max-w-[1440px] flex-col gap-10 px-5 py-20 lg:gap-16 lg:px-20 lg:py-32",
                class
            )>{children()}</div>
        </section>
    }
}

/// The five thin vertical lines behind each desktop section: the two edges of
/// the content column and the middle of each gap in its four-column grid.
///
/// They draw from the top, one after the other, when the section scrolls into
/// view (`grid-line` in style/tailwind.css).
#[component]
pub(crate) fn GridLines() -> impl IntoView {
    view! {
        <div
            use:reveal
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 mx-auto hidden w-full max-w-[1440px] px-20 lg:block"
        >
            <div class="relative h-full">
                <span class="grid-line absolute inset-y-0 left-0 w-px origin-top bg-grid-line [--i:0]"></span>
                <span class="grid-line absolute inset-y-0 left-[calc((100%-72px)/4+12px)] w-px origin-top bg-grid-line [--i:1]"></span>
                <span class="grid-line absolute inset-y-0 left-1/2 w-px origin-top bg-grid-line [--i:2]"></span>
                <span class="grid-line absolute inset-y-0 left-[calc((100%-72px)*3/4+60px)] w-px origin-top bg-grid-line [--i:3]"></span>
                <span class="grid-line absolute inset-y-0 right-0 w-px origin-top bg-grid-line [--i:4]"></span>
            </div>
        </div>
    }
}

/// A big headline, one masked box per line, so each line can rise from behind
/// the bottom edge of its box (`line` and `line-inner` in style/tailwind.css).
///
/// The parent decides when the lines rise: class `intro-lines` plays them at
/// page load, and `use:reveal` plays them when the headline scrolls into view.
///
/// The boxes are keyed by line number. A change of language replaces the text
/// inside them and keeps the boxes, so the animation does not play again.
#[component]
pub(crate) fn Lines(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let count = Memo::new(move |_| text.with(|text| split_lines(text).len()));
    let line = move |index: usize| {
        text.with(|text| {
            split_lines(text)
                .get(index)
                .map_or_else(String::new, ToString::to_string)
        })
    };

    view! {
        <For
            each=move || 0..count.get()
            key=|index| *index
            children=move |index| {
                view! {
                    <span class="line">
                        <span class="line-inner" style=format!("--i: {index}")>
                            // Inline, so its box is as wide as the text. The
                            // browser tests use it to check that a line fits.
                            <span>{move || line(index)}</span>
                        </span>
                    </span>
                    // The boxes are blocks, so this space never shows. It keeps
                    // the words apart in the name that screen readers announce.
                    " "
                }
            }
        />
    }
}

/// The small label with a blue square, such as "What I believe".
#[component]
pub(crate) fn SectionLabel(
    #[prop(optional)] id: Option<&'static str>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <p id=id class=format!("flex items-center gap-3 type-label-lg {class}")>
            <span aria-hidden="true" class="size-2 bg-primary"></span>
            {children()}
        </p>
    }
}
