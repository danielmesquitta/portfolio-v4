//! The navigation and the overlays.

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
/// the desktop Ask AI button, the overlays, and the ⌘K / Ctrl+K shortcut. Every page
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
            class="sr-only focus:not-sr-only focus:fixed focus:top-5 focus:left-5 lg:focus:top-24 focus:z-50 focus:rounded-full focus:bg-primary focus:px-4 focus:py-2 focus:text-primary-foreground"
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
