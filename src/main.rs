//! The Axum server. It renders the Leptos app to HTML and serves the site files.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use axum::{Router, routing::post};
    use leptos::{logging::log, prelude::get_configuration};
    use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
    use portfolio_v4::app::{App, shell};

    // Reads [package.metadata.leptos] from Cargo.toml, or the LEPTOS_* env vars.
    let leptos_options = get_configuration(None)?.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let app = Router::new()
        // Server functions, such as the Ask AI endpoint.
        .route("/api/{*fn_name}", post(leptos_axum::handle_server_fns))
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        // Anything that is not a page: files from the site root, or a 404 page.
        .fallback(file_and_error_handler(shell))
        .with_state(leptos_options);

    log!("listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app.into_make_service()).await?;
    Ok(())
}

// Cargo also builds this binary without the "ssr" feature, for example on a plain
// `cargo check`. The browser entry point is `hydrate` in lib.rs.
#[cfg(not(feature = "ssr"))]
fn main() {}
