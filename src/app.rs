//! The root component, the routes, and the HTML document around them.

use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

use crate::components::ui::button::Button;

/// Builds the full HTML document that the server sends for every page.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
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

/// The root component: page metadata and the route table.
#[component]
pub fn App() -> impl IntoView {
    // Lets components below set the title, stylesheets, and meta tags.
    provide_meta_context();

    view! {
        // cargo-leptos hot-reloads the stylesheet that has id="leptos".
        <Stylesheet id="leptos" href="/pkg/portfolio-v4.css" />
        <Title text="Daniel Mesquita" />

        <Router>
            <main>
                <Routes fallback=|| "Page not found.">
                    <Route path=StaticSegment("") view=HomePage />
                </Routes>
            </main>
        </Router>
    }
}

/// Placeholder home page. The counter shows that hydration works.
#[component]
fn HomePage() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        <section class="flex min-h-screen flex-col items-center justify-center gap-6">
            <h1 class="text-4xl font-bold tracking-tight">"Welcome to Leptos"</h1>
            <Button on:click=move |_| *count.write() += 1>"Clicked " {count} " times"</Button>
        </section>
    }
}
