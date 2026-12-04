//! The navigation and the overlays.

pub(crate) mod ask_ai;
pub(crate) mod phone_menu;
pub(crate) mod quick_menu;
pub(crate) mod terminal;

use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::reactive::computed::ScopedFuture;
use leptos::task::spawn_local;
use leptos_use::{use_document, use_event_listener};

use crate::components::site::modal::{OpenOverlay, Overlay};
use crate::components::site::nav::NavPill;
use crate::i18n::{t, use_i18n};
use ask_ai::{AskAi, AskAiButton};
use phone_menu::PhoneMenu;
use quick_menu::QuickMenu;
use terminal::Terminal;

/// How long a browser without `requestIdleCallback` waits after the page is
/// interactive before it loads the overlays.
const IDLE_FALLBACK: Duration = Duration::from_millis(200);

/// The four overlays.
///
/// `#[lazy]` and the `--split` flag of cargo-leptos (see `SPLIT` in the
/// `Makefile`) move this function, and all code that only it uses, out of the
/// main WebAssembly file into a file of its own. A visitor needs no overlay to
/// read the page, so the page becomes interactive before this code arrives.
/// The first call downloads the file.
#[lazy]
fn overlay_views() -> AnyView {
    view! {
        <QuickMenu />
        <Terminal />
        <AskAi />
        <PhoneMenu />
    }
    .into_any()
}

/// The place in the page where the overlays appear once their code has loaded.
///
/// The download starts when the browser is idle after the page became
/// interactive, so an overlay is ready before most visitors ask for one. It
/// starts at once when a visitor asks for an overlay before that.
///
/// The server renders nothing here. All overlays are closed at page load, so
/// the page looks the same without them.
fn lazy_overlays(state: OpenOverlay) -> impl IntoView {
    // The loaded view waits here until the page shows it. A view cannot move
    // between threads, so the value is local to this one.
    let loaded = StoredValue::new_local(None::<AnyView>);
    let ready = RwSignal::new(false);
    let started = StoredValue::new(false);
    let owner = Owner::current().expect("a component runs inside a reactive owner");

    let load = move || {
        if started.get_value() {
            return;
        }
        started.set_value(true);
        let owner = owner.clone();
        spawn_local(async move {
            // The overlays read context, such as the translations and the
            // open overlay. A task has no context of its own, so the view is
            // built inside the owner of `SiteChrome`.
            let view = owner.with(|| ScopedFuture::new(overlay_views())).await;
            loaded.set_value(Some(view));
            ready.set(true);
        });
    };

    // Effects run only in the browser, after hydration.
    Effect::new({
        let load = load.clone();
        move |_| {
            if request_idle_callback_with_handle(load.clone()).is_err() {
                set_timeout(load.clone(), IDLE_FALLBACK);
            }
        }
    });
    Effect::new(move |_| {
        if state.0.get().is_some() {
            load();
        }
    });

    move || {
        ready
            .get()
            .then(|| loaded.try_update_value(Option::take).flatten())
    }
}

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
        {lazy_overlays(state)}
    }
}
