//! The HTML document, the root component, and the routes.

use leptos::prelude::*;
use leptos_i18n_router::I18nRoute;
use leptos_meta::{HashedStylesheet, Link, MetaTags, provide_meta_context};
use leptos_router::components::{Outlet, Route, Router, Routes};
use leptos_router::path;

use crate::i18n::{I18nContextProvider, Locale};
use crate::logic::platform::Platform;
use crate::logic::today::Today;
use crate::pages::{HomePage, NotFoundPage};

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
                <link rel="icon" href="/favicon.ico" sizes="48x48" />
                <link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png" />
                <link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                // The link to the CSS file. A release build has a hash in the
                // file name, and this component reads it. cargo-leptos
                // hot-reloads the stylesheet that has id="leptos".
                <HashedStylesheet options=options.clone() id="leptos" />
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

/// The Google Analytics script, when `GA_MEASUREMENT_ID` is set on the server.
///
/// Without the variable the page loads no analytics, so local runs stay out of
/// the statistics. The id must look like `G-XXXXXXX`, because it is written
/// into a script.
///
/// The script records the page view at once, in a list. It fetches Google's
/// own code only after the page has loaded and the browser is idle, so that
/// download does not compete with the files of the page. Google's code then
/// reads the list. A visitor who leaves before that is not counted.
fn analytics() -> Option<impl IntoView> {
    let id = std::env::var("GA_MEASUREMENT_ID").ok()?;
    let valid =
        id.starts_with("G-") && id.len() > 2 && id[2..].chars().all(|c| c.is_ascii_alphanumeric());
    if !valid {
        return None;
    }
    // A browser without `requestIdleCallback` uses a timer in its place.
    // The 3 s limit starts the download on a page that is never idle.
    let script = format!(
        "window.dataLayer=window.dataLayer||[];function gtag(){{dataLayer.push(arguments);}}gtag('js',new Date());gtag('config','{id}');\
         addEventListener('load',function(){{(window.requestIdleCallback||function(run){{setTimeout(run,1);}})(function(){{\
         var s=document.createElement('script');s.async=true;s.src='https://www.googletagmanager.com/gtag/js?id={id}';document.head.appendChild(s);\
         }},{{timeout:3000}});}});"
    );
    Some(view! { <script inner_html=script></script> })
}

/// The root component: translations and the route table.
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
    // The same for the platform, which decides the shortcut hint (⌘K or
    // Ctrl K): the server reads it from the request.
    provide_context(SharedValue::new(Platform::detect).into_inner());

    // Effects run only in the browser, after hydration. The attribute tells the
    // browser tests that the page is interactive.
    Effect::new(|_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-hydrated", "");
        }
    });

    view! {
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
