//! The two pages: home and "not found".

use leptos::prelude::*;
use leptos_meta::{Html, Link, Meta, Title};
use leptos_router::hooks::use_location;

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::layout::{ActiveSection, GridLines, Lines};
use crate::components::site::terminal_window::PageTerminal;
use crate::i18n::{I18nSubContextProvider, t, t_string, td_string, use_i18n};
use crate::logic::data::{SHARE_IMAGE, SITE_URL};
use crate::logic::locale::{self, home_path};
use crate::logic::today::Today;
use crate::overlays::SiteChrome;
use crate::sections::about::About;
use crate::sections::belief::Belief;
use crate::sections::contact::{Contact, Footer};
use crate::sections::education::Education;
use crate::sections::hero::Hero;
use crate::sections::lost_request::LostRequest;
use crate::sections::principles::Principles;
use crate::sections::work::Work;
use crate::sections::writing::Writing;

/// Title, description, language links, and link preview tags for the home page.
///
/// The tags render again when the language changes, because `Link` and `Meta`
/// take plain values, not signals.
#[component]
fn HomeMeta() -> impl IntoView {
    let i18n = use_i18n();
    let years = expect_context::<Today>().years_of_experience();
    let alternates = locale::ALL
        .into_iter()
        .map(|target| {
            view! {
                <Link
                    rel="alternate"
                    hreflang=locale::tag(target)
                    href=format!("{SITE_URL}{}", home_path(target))
                />
            }
        })
        .collect_view();

    let per_language = move || {
        let current = i18n.get_locale();
        let url = format!("{SITE_URL}{}", home_path(current));
        let title = td_string!(current, meta.title);
        let description = td_string!(current, meta.description, years = years);
        view! {
            <Title text=title />
            <Meta name="description" content=description.clone() />
            <Link rel="canonical" href=url.clone() />
            <Meta property="og:url" content=url />
            <Meta property="og:title" content=title />
            <Meta property="og:description" content=description />
            <Meta property="og:locale" content=locale::og_locale(current) />
        }
    };

    view! {
        {per_language}
        {alternates}
        <Link rel="alternate" hreflang="x-default" href=format!("{SITE_URL}/") />
        <Meta property="og:type" content="website" />
        <Meta property="og:image" content=format!("{SITE_URL}{SHARE_IMAGE}") />
        <Meta name="twitter:card" content="summary" />
    }
}

#[component]
pub(crate) fn HomePage() -> impl IntoView {
    let i18n = use_i18n();
    provide_context(ActiveSection(RwSignal::new(None)));

    view! {
        <Html attr:lang=move || locale::tag(i18n.get_locale()) />
        <HomeMeta />
        <SiteChrome />
        // The page progress line. CSS grows it from the left as the reader
        // scrolls (`scroll-progress` in style/tailwind.css).
        <div
            aria-hidden="true"
            class="scroll-progress pointer-events-none fixed inset-x-0 top-0 z-40 h-0.5 origin-left bg-primary"
        ></div>
        <main id="main">
            <Hero />
            <Belief />
            <About />
            <Work />
            <Principles />
            <Education />
            <Writing />
            <Contact />
        </main>
        <Footer />
    }
}

/// Shown for any address that is not a page. The server answers with 404.
///
/// The page sits outside `I18nRoute` (a catch-all route inside it would also
/// catch the CSS and WebAssembly files), so it reads the language from the
/// path itself: `/pt/missing` shows the Portuguese page.
#[component]
pub(crate) fn NotFoundPage() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    match locale::from_path(&use_location().pathname.get_untracked()) {
        Some(prefixed) => view! {
            <I18nSubContextProvider initial_locale=Signal::stored(prefixed)>
                <NotFoundContent />
            </I18nSubContextProvider>
        }
        .into_any(),
        None => view! { <NotFoundContent /> }.into_any(),
    }
}

#[component]
fn NotFoundContent() -> impl IntoView {
    let i18n = use_i18n();
    // The terminal of this page. The "Open terminal" button below and the
    // quick menu (inside `SiteChrome`) show it again.
    let terminal = PageTerminal::new();
    provide_context(terminal);

    view! {
        <Html attr:lang=move || locale::tag(i18n.get_locale()) />
        <Title text=move || t_string!(i18n, meta.not_found_title) />
        <Meta name="robots" content="noindex" />
        <SiteChrome />
        // `intro-grid` draws the grid lines with the page load, as in the hero.
        <div class="intro-grid relative">
            <GridLines />
            // A phone shows one column: the headline, the text, the terminal,
            // and the button. The 112 px at the bottom keep them above the
            // navigation pill. Desktop puts the terminal in the right half.
            <main
                id="main"
                class="relative mx-auto flex min-h-dvh w-full max-w-[1440px] flex-col gap-6 px-5 pt-10 pb-28 lg:grid lg:grid-cols-2 lg:content-start lg:gap-x-0 lg:gap-y-8 lg:px-20 lg:pt-32 lg:pb-24"
            >
                // A size container: on desktop the headline reads its width,
                // so a line never reaches the terminal. "NO SUCH" is 3.016
                // times the font size wide, so a font size of 33.15% of the
                // width fills the column. The line must never break in two:
                // that would make the page, and the terminal, one line
                // taller. A line in another language must not be wider than
                // that one.
                <div class="@container flex flex-col gap-6 lg:gap-12 lg:pr-9">
                    <h1 class="intro-lines type-hero lg:[font-size:min(12.5rem,33.15cqi)] lg:whitespace-nowrap">
                        <Lines text=Signal::derive(move || {
                            t_string!(i18n, not_found.headline).to_string()
                        }) />
                    </h1>
                    <p class="intro type-lead text-muted-foreground [--i:2] lg:max-w-[520px]">
                        {t!(i18n, not_found.text)}
                    </p>
                </div>
                <LostRequest />
                <div class="intro flex flex-wrap gap-3 [--i:3] lg:col-start-1 lg:row-start-2">
                    <a
                        href=move || home_path(i18n.get_locale())
                        class=button_class(ButtonVariant::Default, ButtonSize::Pill, "")
                    >
                        {t!(i18n, not_found.home)}
                    </a>
                    // Shows the terminal again, from its first lines. The
                    // button shows only while the terminal is closed. On a
                    // phone the terminal cannot close, so the button never
                    // shows there.
                    <button
                        node_ref=terminal.opener
                        type="button"
                        on:click=move |_| terminal.reopen()
                        class=button_class(ButtonVariant::Line, ButtonSize::Pill, "hidden")
                        class=("lg:inline-flex", move || terminal.closed.get())
                    >
                        {t!(i18n, quick_menu.open_terminal)}
                    </button>
                </div>
            </main>
        </div>
    }
}
