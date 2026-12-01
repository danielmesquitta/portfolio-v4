//! The navigation pill and the language switch.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use leptos_use::{UseElementSizeReturn, use_element_size};
use tw_merge::tw_merge;

use super::icon::{Icon, IconName};
use super::layout::ActiveSection;
use super::modal::{Overlay, use_overlay};
use crate::components::ui::kbd::Kbd;
use crate::i18n::{Locale, t, t_string, use_i18n};
use crate::locale::{self, section_href, switch_href, switch_locale};

/// The side of the square marker under the active link, in pixels (`size-1.5`).
const MARKER_SIZE: f64 = 6.0;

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
                                "transition-colors",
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

/// The navigation pill. It stays at the top of the window.
///
/// Desktop: name, section links, languages, and the quick menu button.
/// Phone: name, languages, and the menu button.
#[component]
pub(crate) fn NavPill() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let active = use_context::<ActiveSection>();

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
        <header class="pointer-events-none fixed inset-x-0 top-5 z-40 flex justify-center px-5 lg:top-6">
            <nav
                aria-label=move || t_string!(i18n, nav.label)
                class="pointer-events-auto flex h-14 w-full items-center justify-between gap-8 rounded-full border bg-card px-6 lg:w-auto lg:justify-start"
            >
                <a href=move || section_href(i18n.get_locale(), "top") class="type-label-lg">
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
                <div class="flex items-center gap-4">
                    <LangSwitch />
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        aria-keyshortcuts="Meta+K Control+K"
                        on:click=move |_| overlay.open(Overlay::QuickMenu)
                        class="hidden h-9 items-center gap-2 rounded-full bg-secondary px-3 text-muted-foreground transition hover:text-foreground active:scale-[0.98] lg:inline-flex"
                    >
                        <Icon name=IconName::Search />
                        <span class="type-label">{t!(i18n, nav.search)}</span>
                        <Kbd>
                            <Icon name=IconName::Command class="size-3" />
                            "K"
                        </Kbd>
                    </button>
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        aria-label=move || t_string!(i18n, nav.open_menu)
                        on:click=move |_| overlay.open(Overlay::PhoneMenu)
                        class="inline-flex size-9 items-center justify-center rounded-full bg-secondary transition active:scale-[0.96] lg:hidden"
                    >
                        <Icon name=IconName::Menu class="size-[18px]" />
                    </button>
                </div>
            </nav>
        </header>
    }
}
