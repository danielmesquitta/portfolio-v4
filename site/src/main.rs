//! The tool of the site, with two jobs:
//!
//! - `portfolio-v4` or `portfolio-v4 serve`: the dev server. It renders the
//!   Leptos app to HTML for each request and serves the site files.
//!   `cargo leptos watch` starts it (`make dev`).
//! - `portfolio-v4 export`: writes every page as an HTML file into the site
//!   folder, for Cloudflare, and the prompt of the Ask AI model into a file
//!   for the build of the Worker (`make build`).
//! - `portfolio-v4 prompt`: writes only the prompt (`make prompt`).
//!
//! It does not run in production. Cloudflare serves the exported files, and
//! the Worker in `worker/` answers the Ask AI chat.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::get_configuration;
    use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
    use portfolio_v4::app::{App, shell};
    use portfolio_v4::{export, write_prompt};

    let mode = std::env::args().nth(1);
    // Before the settings: this mode needs none of them.
    if mode.as_deref() == Some("prompt") {
        log!("wrote the Ask AI prompt to {}", write_prompt()?.display());
        return Ok(());
    }

    // Reads the LEPTOS_* environment variables. cargo-leptos sets them from
    // [package.metadata.leptos] in Cargo.toml, and the `Makefile` sets them
    // for an export.
    let leptos_options = get_configuration(None)?.leptos_options;
    let routes = generate_route_list(App);

    let app = Router::new()
        // The pages, and one route for each server function: `/api/ask`.
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        // Anything that is not a page: files from the site root, or a 404 page.
        .fallback(file_and_error_handler(shell))
        .with_state(leptos_options.clone());

    match mode.as_deref() {
        None | Some("serve") => {
            let addr = leptos_options.site_addr;
            log!("listening on http://{addr}");
            let listener = tokio::net::TcpListener::bind(&addr).await?;
            axum::serve(listener, app.into_make_service()).await?;
        }
        Some("export") => {
            export(app, &leptos_options).await?;
            log!("wrote the pages to {}", leptos_options.site_root);
            log!("wrote the Ask AI prompt to {}", write_prompt()?.display());
        }
        Some(other) => {
            return Err(
                format!("unknown mode {other:?}: use `serve`, `export`, or `prompt`").into(),
            );
        }
    }
    Ok(())
}

// Cargo also builds this binary without the "ssr" feature, for example on a plain
// `cargo check`. The browser entry point is `hydrate` in lib.rs.
#[cfg(not(feature = "ssr"))]
fn main() {}
