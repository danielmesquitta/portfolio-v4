//! The navigation, the overlays, and the splash screen.

pub(crate) mod ask_ai;
pub(crate) mod phone_menu;
pub(crate) mod quick_menu;
pub(crate) mod terminal;

use leptos::ev;
use leptos::prelude::*;
use leptos_use::{use_document, use_event_listener};

use crate::components::site::modal::{OpenOverlay, Overlay};
use crate::components::site::nav::NavPill;
use crate::i18n::{t, use_i18n};
use ask_ai::{AskAi, AskAiButton};
use phone_menu::PhoneMenu;
use quick_menu::QuickMenu;
use terminal::Terminal;

/// Everything around the page content: the skip link, the navigation pill,
/// the Ask AI button, the overlays, and the ⌘K / Ctrl+K shortcut. Every page
/// renders it once.
#[component]
pub(crate) fn SiteChrome() -> impl IntoView {
    let i18n = use_i18n();
    let state = OpenOverlay(RwSignal::new(None));
    provide_context(state);

    let _ = use_event_listener(use_document(), ev::keydown, move |event| {
        let shortcut =
            (event.meta_key() || event.ctrl_key()) && event.key().eq_ignore_ascii_case("k");
        if shortcut {
            event.prevent_default();
            if state.0.get_untracked() == Some(Overlay::QuickMenu) {
                state.close();
            } else {
                state.open(Overlay::QuickMenu);
            }
        }
    });

    view! {
        <a
            href="#main"
            class="sr-only focus:not-sr-only focus:fixed focus:top-24 focus:left-5 focus:z-50 focus:rounded-full focus:bg-primary focus:px-4 focus:py-2 focus:text-primary-foreground"
        >
            {t!(i18n, nav.skip)}
        </a>
        <NavPill />
        <AskAiButton />
        <QuickMenu />
        <Terminal />
        <AskAi />
        <PhoneMenu />
    }
}

/// The loading screen on the first visit in a browser session.
///
/// It runs on CSS alone (see `.splash` in style/tailwind.css): a counter and a
/// bar run to 100, then it lifts up like a curtain and is gone at 1.7 s. An
/// inline script in the document head hides it on later visits. Screen readers
/// skip it.
#[component]
pub(crate) fn Splash() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div
            aria-hidden="true"
            class="splash fixed inset-0 z-50 flex-col justify-between bg-background p-5 lg:p-20"
        >
            <div class="flex flex-col gap-2">
                <p class="type-title">"Daniel Mesquita"</p>
                <p class="type-lead text-muted-foreground">{t!(i18n, splash.role)}</p>
            </div>
            <div class="flex flex-col gap-6">
                <p class="type-hero tabular-nums">
                    <span class="splash-count"></span>
                </p>
                <div class="h-10 bg-muted lg:h-14">
                    <div class="splash-bar h-full bg-primary"></div>
                </div>
            </div>
        </div>
    }
}
