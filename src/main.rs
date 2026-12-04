//! The Axum server. It renders the Leptos app to HTML and serves the site files.

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::net::SocketAddr;

    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::{get_configuration, provide_context};
    use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
    use portfolio_v4::app::{App, shell};
    use portfolio_v4::{AskState, with_delivery_layers};

    // Loads the settings in .env, such as OPENAI_API_KEY, on a developer
    // machine. A variable that is already set wins. A host sets real variables
    // and has no .env file, so a missing file is not an error.
    let _ = dotenvy::dotenv();

    // Reads [package.metadata.leptos] from Cargo.toml, or the LEPTOS_* env vars.
    let leptos_options = get_configuration(None)?.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);
    let ask = AskState::from_env().await?;

    let app = Router::new()
        // The pages, and one route for each server function, such as
        // `/api/ask`. The closure runs for every request and gives the Ask AI
        // endpoint its state as Leptos context.
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || provide_context(ask.clone()),
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        // Anything that is not a page: files from the site root, or a 404 page.
        .fallback(file_and_error_handler(shell))
        .with_state(leptos_options.clone());
    // Compresses the pages and tells browsers how long to keep the files.
    let app = with_delivery_layers(app, &leptos_options);

    log!("listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    // With connect info, a handler can read the address of the visitor. The
    // Ask AI limits count questions per address.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

// Cargo also builds this binary without the "ssr" feature, for example on a plain
// `cargo check`. The browser entry point is `hydrate` in lib.rs.
#[cfg(not(feature = "ssr"))]
fn main() {}
