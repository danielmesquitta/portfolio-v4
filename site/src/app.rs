//! The HTML document, the root component, and the routes.

use leptos::prelude::*;
use leptos_i18n_router::I18nRoute;
use leptos_meta::{HashedStylesheet, Link, MetaTags, provide_meta_context};
use leptos_router::components::{Outlet, Route, Router, Routes};
use leptos_router::path;

use crate::i18n::{I18nContextProvider, Locale};
use crate::logic::today::Today;
use crate::pages::{HomePage, NotFoundPage};

/// Builds the full HTML document of every page.
///
/// `make build` writes each page to a file once, and every visitor gets that
/// file. So nothing here may depend on the request. What differs from visitor
/// to visitor is decided in the browser, by [`BOOT_SCRIPT`].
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
                // Before the stylesheet loads and before the page is drawn.
                <script inner_html=BOOT_SCRIPT></script>
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

/// What the server did for each request before the pages became files. It
/// runs in the `<head>`, so the visitor never sees the page change.
///
/// 1. It marks Apple devices with `data-apple` on `<html>`. CSS then shows ⌘K
///    as the shortcut hint, not Ctrl K (`ShortcutHint` in `nav.rs`).
/// 2. At `/` it sends the visitor to `/pt` or `/es`: by the language cookie of
///    `leptos_i18n` when it is set, else by the first language of the browser
///    that the site has. English stays at `/`. Without JavaScript the page is
///    English, and the language switch is a plain link.
///
/// The dev server still redirects by itself first, with the same rule, so
/// there the second part finds nothing to do.
const BOOT_SCRIPT: &str = "(function(){\
var d=document.documentElement;\
if(/Macintosh|Mac OS X|iPhone|iPad|iPod/.test(navigator.userAgent))d.setAttribute('data-apple','');\
if(location.pathname!=='/')return;\
var known=/^(en|pt|es)$/;\
var cookie=document.cookie.match(/(?:^|; )i18n_pref_locale=([^;]*)/);\
var wanted=cookie&&known.test(cookie[1])?[cookie[1]]:(navigator.languages||[navigator.language||'']);\
for(var i=0;i<wanted.length;i++){\
var language=String(wanted[i]).toLowerCase().split('-')[0];\
if(!known.test(language))continue;\
if(language!=='en')location.replace('/'+language+location.search+location.hash);\
return;\
}\
})();";

/// The root component: translations and the route table.
///
/// `I18nRoute` serves English at `/` and the other languages at `/pt` and
/// `/es`. `/en` also opens English, so old links keep working.
#[component]
pub fn App() -> impl IntoView {
    // Lets components below set the title, stylesheets, and meta tags.
    provide_meta_context();

    // The date of the build goes into the HTML. The browser reads that value
    // during hydration, so both render the same year and the same years of
    // experience. A deploy on the first day of each month keeps it current
    // (`.github/workflows/ci.yml`).
    provide_context(SharedValue::new(Today::now).into_inner());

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
