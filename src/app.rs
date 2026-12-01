//! The HTML document, the root component, and the routes.

use leptos::prelude::*;
use leptos_i18n_router::I18nRoute;
use leptos_meta::{Link, MetaTags, Stylesheet, provide_meta_context};
use leptos_router::components::{Outlet, Route, Router, Routes};
use leptos_router::path;

use crate::i18n::{I18nContextProvider, Locale};
use crate::overlays::Splash;
use crate::pages::{HomePage, NotFoundPage};
use crate::today::Today;

/// Hides the splash screen after the first visit in a browser session. It runs
/// in <head>, before the page paints, so a repeat visit never shows the splash.
const SPLASH_SCRIPT: &str = r#"try{if(sessionStorage.getItem("splash")){document.documentElement.classList.add("no-splash")}else{sessionStorage.setItem("splash","1")}}catch(e){}"#;

/// Builds the full HTML document that the server sends for every page.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        // Each page sets `lang` on this element (see pages.rs).
        <html class="dark">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="theme-color" content="#000000" />
                <script inner_html=SPLASH_SCRIPT></script>
                <link rel="icon" href="/favicon.ico" sizes="48x48" />
                <link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png" />
                <link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
                {analytics()}
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

/// The Google Analytics tags, when `GA_MEASUREMENT_ID` is set on the server.
///
/// Without the variable the page loads no analytics, so local runs stay out of
/// the statistics. The id must look like `G-XXXXXXX`, because it is written
/// into a script.
fn analytics() -> Option<impl IntoView> {
    let id = std::env::var("GA_MEASUREMENT_ID").ok()?;
    let valid =
        id.starts_with("G-") && id.len() > 2 && id[2..].chars().all(|c| c.is_ascii_alphanumeric());
    if !valid {
        return None;
    }
    let setup = format!(
        "window.dataLayer=window.dataLayer||[];function gtag(){{dataLayer.push(arguments);}}gtag('js',new Date());gtag('config','{id}');"
    );
    Some(view! {
        <script async src=format!("https://www.googletagmanager.com/gtag/js?id={id}")></script>
        <script inner_html=setup></script>
    })
}

/// The root component: translations, the splash screen, and the route table.
///
/// `I18nRoute` serves English at `/` and the other languages at `/pt` and
/// `/es`. `/en` also opens English, so old links keep working.
#[component]
pub fn App() -> impl IntoView {
    // Lets components below set the title, stylesheets, and meta tags.
    provide_meta_context();

    // The server reads the date and sends it inside the HTML. The browser reads
    // that value during hydration, so both render the same year and the same
    // years of experience.
    provide_context(SharedValue::new(Today::now).into_inner());

    // Effects run only in the browser, after hydration. The attribute tells the
    // browser tests that the page is interactive.
    Effect::new(|_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-hydrated", "");
        }
    });

    view! {
        // cargo-leptos hot-reloads the stylesheet that has id="leptos".
        <Stylesheet id="leptos" href="/pkg/portfolio-v4.css" />
        // The display font sets the first view (the hero), so fetch it early.
        <Link
            rel="preload"
            href="/fonts/barlow-condensed-latin-700-normal.woff2"
            as_="font"
            type_="font/woff2"
            crossorigin="anonymous"
        />
        // Each page sets `lang` itself: the 404 page can use another language
        // than the root context, and two `lang` attributes would be invalid.
        <I18nContextProvider set_lang_attr_on_html=false>
            <Splash />
            <Router>
                <Routes fallback=NotFoundPage>
                    <I18nRoute<Locale, _, _> view=Outlet>
                        <Route path=path!("/") view=HomePage />
                    </I18nRoute<Locale, _, _>>
                </Routes>
            </Router>
        </I18nContextProvider>
    }
}
