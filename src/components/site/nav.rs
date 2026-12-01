//! The navigation pill and the language switch.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos_use::{UseElementSizeReturn, use_document, use_element_size, use_event_listener};
use tw_merge::tw_merge;

use super::icon::{Icon, IconName};
use super::layout::ActiveSection;
use super::modal::{Overlay, use_overlay};
use crate::components::ui::kbd::Kbd;
use crate::i18n::{Locale, t, t_string, use_i18n};
use crate::locale::{self, section_href, switch_href, switch_locale};
use crate::platform::Platform;

/// The side of the square marker under the active link, in pixels (`size-1.5`).
const MARKER_SIZE: f64 = 6.0;

/// How far the reader must scroll, in pixels, before the phone bar hides or
/// returns. A smaller move is noise, such as a finger that rests on the screen.
const BAR_SCROLL_STEP: f64 = 8.0;

/// The phone bar always shows this close, in pixels, to the top and to the
/// end of the page.
const BAR_EDGE: f64 = 80.0;

/// Where the phone bar stands while the reader scrolls: out of view on the way
/// down, back in view on the way up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BarScroll {
    /// The scroll offset at the last change of direction, or the last one
    /// near an edge of the page. A slow scroll adds up from here.
    anchor: f64,
    pub(crate) hidden: bool,
}

impl BarScroll {
    /// The state after a scroll to offset `y`. `max_y` is the largest offset
    /// the page can reach.
    pub(crate) fn after(self, y: f64, max_y: f64) -> Self {
        if y < BAR_EDGE || y > max_y - BAR_EDGE {
            return Self {
                anchor: y,
                hidden: false,
            };
        }
        let moved = y - self.anchor;
        if moved.abs() <= BAR_SCROLL_STEP {
            return self;
        }
        Self {
            anchor: y,
            hidden: moved > 0.0,
        }
    }
}

/// The scroll offset of the page and the largest offset it can reach.
fn page_scroll() -> Option<(f64, f64)> {
    let window = window();
    let y = window.scroll_y().ok()?;
    let window_height = window.inner_height().ok()?.as_f64()?;
    let page_height = document().document_element()?.scroll_height();
    Some((y, f64::from(page_height) - window_height))
}

/// How the language switch names each language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LangLabel {
    /// "EN", "PT", "ES"
    #[default]
    Code,
    /// "English", "Português", "Español"
    Name,
}

/// Links to the three languages. The current one is white.
///
/// Each link works without JavaScript. With JavaScript, a click changes the
/// language in place, so the page keeps its scroll position.
#[component]
pub(crate) fn LangSwitch(
    #[prop(optional)] label: LangLabel,
    #[prop(optional, into)] class: String,
    #[prop(optional)] link_class: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let links = locale::ALL
        .into_iter()
        .map(|target: Locale| {
            let current = move || i18n.get_locale() == target;
            let on_click = move |event: ev::MouseEvent| {
                event.prevent_default();
                switch_locale(i18n, target);
            };
            let text = match label {
                LangLabel::Code => locale::short_code(target),
                LangLabel::Name => locale::own_name(target),
            };
            view! {
                <li>
                    <a
                        href=switch_href(target)
                        hreflang=locale::tag(target)
                        lang=locale::tag(target)
                        aria-label=locale::own_name(target)
                        aria-current=move || current().then_some("true")
                        on:click=on_click
                        class=move || {
                            tw_merge!(
                                "tap-area transition-colors",
                                if current() {
                                    "text-foreground"
                                } else {
                                    "text-muted-foreground hover:text-foreground"
                                },
                                link_class
                            )
                        }
                    >
                        {text}
                    </a>
                </li>
            }
        })
        .collect_view();

    view! {
        <ul
            aria-label=move || t_string!(i18n, nav.language)
            class=tw_merge!("flex items-center gap-2 type-label", class)
        >
            {links}
        </ul>
    }
}

/// True while the phone bar is out of view: the reader scrolls down.
fn use_bar_hidden() -> Signal<bool> {
    let bar = RwSignal::new(BarScroll::default());
    // The viewport scroll event fires on the document.
    let _ = use_event_listener(use_document(), ev::scroll, move |_| {
        if let Some((y, max_y)) = page_scroll() {
            let next = bar.get_untracked().after(y, max_y);
            if next != bar.get_untracked() {
                bar.set(next);
            }
        }
    });
    Signal::derive(move || bar.get().hidden)
}

/// The keys that open the quick menu: ⌘K on Apple devices, Ctrl K elsewhere.
#[component]
fn ShortcutHint() -> impl IntoView {
    let keys = match use_context::<Platform>().unwrap_or(Platform::Other) {
        Platform::Apple => view! {
            <Icon name=IconName::Command class="size-3" />
            "K"
        }
        .into_any(),
        Platform::Other => "Ctrl K".into_any(),
    };
    view! { <Kbd>{keys}</Kbd> }
}

/// A link to a home page section. It turns white while that section is in view.
#[component]
fn NavLink(id: &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let active = use_context::<ActiveSection>();
    let is_active = move || active.is_some_and(|a| a.0.get() == Some(id));

    view! {
        <li>
            <a
                href=move || section_href(i18n.get_locale(), id)
                data-nav=id
                aria-current=move || is_active().then_some("location")
                class=move || {
                    if is_active() {
                        "text-foreground transition-colors"
                    } else {
                        "text-muted-foreground transition-colors hover:text-foreground"
                    }
                }
            >
                {children()}
            </a>
        </li>
    }
}

/// The navigation pill.
///
/// Desktop: at the top of the window, with the name, the section links, the
/// languages, and the quick menu button.
///
/// Phone: at the bottom, where a thumb reaches it, with the name, the Ask AI
/// button, and the menu button. It slides out of view while the reader scrolls
/// down and returns on a scroll up, so it never covers the text being read.
/// Without JavaScript it stays in view.
#[component]
pub(crate) fn NavPill() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let active = use_context::<ActiveSection>();
    let bar_hidden = use_bar_hidden();

    // The marker: a blue square that slides under the link of the section in
    // view. `marker_x` is its left edge inside the list, in pixels.
    let list = NodeRef::<html::Ul>::new();
    let UseElementSizeReturn {
        width: list_width, ..
    } = use_element_size(list);
    let marker_x = RwSignal::new(None::<f64>);
    // True one frame after the first position. CSS shows the marker and turns
    // on its slide only then, so it fades in at its place and does not slide
    // in from the left edge of the list.
    let marker_placed = RwSignal::new(false);

    Effect::new(move |_| {
        // A link changes its width with the language and when the font loads.
        // Both change the width of the list, so the marker is measured again.
        list_width.track();
        let Some(id) = active.and_then(|active| active.0.get()) else {
            return;
        };
        let Some(list) = list.get() else { return };
        let link = list
            .query_selector(&format!("[data-nav='{id}']"))
            .ok()
            .flatten()
            .and_then(|link| link.dyn_into::<web_sys::HtmlElement>().ok());
        let Some(link) = link else { return };
        // The list is the offset parent of its links (it has `relative`).
        let center = f64::from(link.offset_left()) + f64::from(link.offset_width()) / 2.0;
        marker_x.set(Some(center - MARKER_SIZE / 2.0));
        if !marker_placed.get_untracked() {
            request_animation_frame(move || marker_placed.set(true));
        }
    });

    view! {
        // The slide is for the phone only (`max-lg`). A key press that moves
        // focus into a hidden bar brings it back (`not-focus-within`).
        <header
            data-hidden=move || bar_hidden.get().then_some("")
            class="pointer-events-none fixed inset-x-0 bottom-5 z-40 flex justify-center px-5 transition-transform duration-300 ease-out-quart motion-reduce:transition-none max-lg:data-[hidden]:not-focus-within:translate-y-[calc(100%+1.25rem)] lg:top-6 lg:bottom-auto"
        >
            // On a phone the 44 px buttons sit 6 px from the edge of the
            // 56 px pill, so their circles follow its round end.
            <nav
                aria-label=move || t_string!(i18n, nav.label)
                class="pointer-events-auto flex h-14 w-full items-center justify-between gap-8 rounded-full border bg-card pr-1.5 pl-6 lg:w-auto lg:justify-start lg:px-6"
            >
                <a
                    href=move || section_href(i18n.get_locale(), "top")
                    class="tap-area type-label-lg"
                >
                    "danielmesquitta"
                </a>
                <ul node_ref=list class="relative hidden items-center gap-6 type-label lg:flex">
                    // The same order as the sections on the page.
                    <NavLink id="about">{t!(i18n, nav.about)}</NavLink>
                    <NavLink id="work">{t!(i18n, nav.work)}</NavLink>
                    <NavLink id="education">{t!(i18n, nav.education)}</NavLink>
                    <NavLink id="writing">{t!(i18n, nav.writing)}</NavLink>
                    <NavLink id="contact">{t!(i18n, nav.contact)}</NavLink>
                    // `aria-current` on the link already names the section for
                    // screen readers, so the marker is hidden from them.
                    <li
                        aria-hidden="true"
                        data-on=move || marker_placed.get().then_some("")
                        style:translate=move || format!("{}px 0", marker_x.get().unwrap_or(0.0))
                        class="nav-marker pointer-events-none absolute -bottom-3 left-0 size-1.5 bg-primary"
                    ></li>
                </ul>
                <div class="flex items-center gap-2 lg:gap-4">
                    // A phone has the languages in its menu and in the footer.
                    <LangSwitch class="hidden lg:flex" />
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        aria-keyshortcuts="Meta+K Control+K"
                        on:click=move |_| overlay.open(Overlay::QuickMenu)
                        class="hidden h-9 items-center gap-2 rounded-full bg-secondary px-3 text-muted-foreground transition hover:text-foreground active:scale-[0.98] lg:inline-flex"
                    >
                        <Icon name=IconName::Search />
                        <span class="type-label">{t!(i18n, nav.search)}</span>
                        <ShortcutHint />
                    </button>
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        aria-label=move || t_string!(i18n, quick_menu.ask_ai)
                        on:click=move |_| overlay.open(Overlay::AskAi)
                        class="inline-flex size-11 items-center justify-center rounded-full bg-secondary transition active:scale-[0.96] lg:hidden"
                    >
                        <Icon name=IconName::MessageCircle class="size-5 text-primary" />
                    </button>
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        aria-label=move || t_string!(i18n, nav.open_menu)
                        on:click=move |_| overlay.open(Overlay::PhoneMenu)
                        class="inline-flex size-11 items-center justify-center rounded-full bg-secondary transition active:scale-[0.96] lg:hidden"
                    >
                        <Icon name=IconName::Menu class="size-[18px]" />
                    </button>
                </div>
            </nav>
        </header>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long page: the bar can hide between 80 and 4920.
    const MAX_Y: f64 = 5000.0;

    fn scroll(from: BarScroll, offsets: &[f64]) -> BarScroll {
        offsets.iter().fold(from, |state, y| state.after(*y, MAX_Y))
    }

    #[test]
    fn the_bar_shows_at_the_top_of_the_page() {
        assert!(!scroll(BarScroll::default(), &[0.0, 40.0, 79.0]).hidden);
    }

    #[test]
    fn a_scroll_down_hides_the_bar_and_a_scroll_up_returns_it() {
        let down = scroll(BarScroll::default(), &[60.0, 200.0, 400.0]);
        assert!(down.hidden, "the bar stayed after a scroll down");
        let up = scroll(down, &[380.0]);
        assert!(!up.hidden, "the bar stayed away after a scroll up");
    }

    #[test]
    fn a_small_move_changes_nothing() {
        let down = scroll(BarScroll::default(), &[60.0, 400.0]);
        assert!(scroll(down, &[396.0]).hidden);
        let up = scroll(down, &[300.0]);
        assert!(!scroll(up, &[304.0]).hidden);
    }

    #[test]
    fn a_slow_scroll_adds_up() {
        // Each step is under the threshold, but together they pass it.
        let up = scroll(BarScroll::default(), &[60.0, 400.0, 300.0]);
        assert!(scroll(up, &[303.0, 306.0, 309.0]).hidden);
    }

    #[test]
    fn the_bar_returns_at_the_end_of_the_page() {
        let down = scroll(BarScroll::default(), &[60.0, 4000.0]);
        assert!(down.hidden);
        assert!(!scroll(down, &[4950.0]).hidden);
    }
}
