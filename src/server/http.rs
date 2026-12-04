//! Response headers that make the site load faster: compressed pages, and
//! files that a browser may keep.
//!
//! The site files in `target/site` are compressed at build time
//! (`--precompress` in the `Makefile`), and `leptos_axum` sends the `.br` or
//! `.gz` file when the browser accepts it. A page is built for each request,
//! so this module compresses it on the way out.

use axum::Router;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode, Version};
use axum::middleware::{self, Next};
use axum::response::Response;
use leptos::prelude::LeptosOptions;
use tower_http::compression::CompressionLayer;

/// A file that never changes under its name: a browser keeps it for a year
/// and does not ask the server again.
const FOREVER: &str = "public, max-age=31536000, immutable";

/// A file that may change under its name, such as an image that gets a better
/// version. A browser keeps it for a day. For the week after, it shows its
/// copy at once and asks the server in the background.
const ONE_DAY: &str = "public, max-age=86400, stale-while-revalidate=604800";

/// The browser asks the server before each use. The answer is a short "not
/// modified" when the file is the same.
const ALWAYS_ASK: &str = "no-cache";

/// How cargo-leptos named the files in `/pkg`: the WebAssembly, the JS, and
/// the CSS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PkgNames {
    /// The name holds a hash of the content, such as
    /// `portfolio-v4.<hash>.wasm`. A release build does this
    /// (`LEPTOS_HASH_FILES` in the `Makefile`).
    Hashed,
    /// The name is the same after every build. A debug build does this.
    Plain,
}

impl PkgNames {
    fn of(options: &LeptosOptions) -> Self {
        if options.hash_files {
            Self::Hashed
        } else {
            Self::Plain
        }
    }
}

/// The `Cache-Control` value for the file at `path`. `None` for a page and
/// for the Ask AI endpoint: the server builds those for each request.
fn cache_control(path: &str, names: PkgNames) -> Option<&'static str> {
    const ICONS: [&str; 2] = [".png", ".ico"];

    if path.starts_with("/pkg/") {
        return Some(match names {
            PkgNames::Hashed => FOREVER,
            PkgNames::Plain => ALWAYS_ASK,
        });
    }
    let asset = path.starts_with("/fonts/")
        || path.starts_with("/images/")
        || ICONS.iter().any(|extension| path.ends_with(extension));
    asset.then_some(ONE_DAY)
}

/// Adds `Cache-Control` to an answer that carries a site file.
async fn cache_headers(State(names): State<PkgNames>, request: Request, next: Next) -> Response {
    let policy = cache_control(request.uri().path(), names);
    let mut response = next.run(request).await;

    let status = response.status();
    let has_file = status.is_success() || status == StatusCode::NOT_MODIFIED;
    if let (Some(policy), true) = (policy, has_file) {
        let headers = response.headers_mut();
        headers.insert(CACHE_CONTROL, HeaderValue::from_static(policy));
        // The same address answers with the brotli, the gzip, or the plain
        // file. A cache between the server and the browser must keep them
        // apart, or it gives brotli to a browser that cannot read it.
        headers.append(VARY, HeaderValue::from_static("accept-encoding"));
    }
    response
}

/// True for a page. Only pages are compressed here:
///
/// - The site files are compressed at build time.
/// - The Ask AI answer is a stream of plain text. A compressor collects text
///   before it sends any, so the words would arrive in bursts.
fn is_page(_: StatusCode, _: Version, headers: &HeaderMap, _: &Extensions) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|content_type| content_type.starts_with("text/html"))
}

fn with_layers(router: Router, names: PkgNames) -> Router {
    router
        .layer(middleware::from_fn_with_state(names, cache_headers))
        .layer(CompressionLayer::new().compress_when(is_page))
}

/// Makes every answer of `router` cheaper to download.
///
/// A page is compressed with brotli or gzip, whichever the browser accepts. A
/// site file gets a `Cache-Control` header, so a browser keeps it between
/// visits. `options` says whether the files in `/pkg` have hashed names, which
/// decides how long a browser may keep them.
pub fn with_delivery_layers(router: Router, options: &LeptosOptions) -> Router {
    with_layers(router, PkgNames::of(options))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::header::{ACCEPT_ENCODING, CONTENT_ENCODING};
    use axum::response::{Html, IntoResponse};
    use axum::routing::get;
    use tower::ServiceExt;

    use super::*;

    #[test]
    fn a_hashed_pkg_file_is_kept_for_a_year() {
        let policy = cache_control("/pkg/portfolio-v4.abc.wasm", PkgNames::Hashed);
        assert_eq!(policy, Some(FOREVER));
    }

    #[test]
    fn a_plain_pkg_file_is_checked_before_each_use() {
        let policy = cache_control("/pkg/portfolio-v4.wasm", PkgNames::Plain);
        assert_eq!(policy, Some(ALWAYS_ASK));
    }

    #[test]
    fn fonts_images_and_icons_are_kept_for_a_day() {
        for path in [
            "/fonts/barlow-latin-400-normal.woff2",
            "/images/work-reddit.webp",
            "/favicon.ico",
            "/apple-touch-icon.png",
        ] {
            assert_eq!(
                cache_control(path, PkgNames::Hashed),
                Some(ONE_DAY),
                "path {path}"
            );
        }
    }

    #[test]
    fn pages_and_the_ask_endpoint_get_no_cache_header() {
        for path in ["/", "/pt", "/en", "/api/ask", "/pt/missing"] {
            assert_eq!(cache_control(path, PkgNames::Hashed), None, "path {path}");
        }
    }

    #[test]
    fn the_leptos_options_choose_the_pkg_names() {
        let plain = LeptosOptions::builder().output_name("site").build();
        let hashed = LeptosOptions::builder()
            .output_name("site")
            .hash_files(true)
            .build();
        assert_eq!(PkgNames::of(&plain), PkgNames::Plain);
        assert_eq!(PkgNames::of(&hashed), PkgNames::Hashed);
    }

    /// Long enough that a compressed answer is smaller than a plain one.
    fn long_text() -> String {
        "Daniel builds systems in Go and Rust. ".repeat(100)
    }

    /// A small site: a page, a text stream like the Ask AI answer, one file
    /// in `/pkg`, and one address with no file.
    fn site(names: PkgNames) -> Router {
        let router = Router::new()
            .route("/", get(|| async { Html(long_text()) }))
            .route("/api/ask", get(|| async { long_text() }))
            .route("/pkg/site.wasm", get(|| async { long_text() }))
            .route(
                "/images/missing.webp",
                get(|| async { StatusCode::NOT_FOUND.into_response() }),
            );
        with_layers(router, names)
    }

    /// Asks `site` for `path`, as a browser that accepts brotli and gzip.
    async fn answer(site: Router, path: &str) -> Response {
        let request = Request::builder()
            .uri(path)
            .header(ACCEPT_ENCODING, "gzip, br")
            .body(Body::empty())
            .expect("the request has a valid address and header");
        site.oneshot(request)
            .await
            .expect("the router answers every request")
    }

    #[tokio::test]
    async fn a_page_is_compressed_and_has_no_cache_header() {
        let response = answer(site(PkgNames::Hashed), "/").await;
        assert_eq!(
            response.headers().get(CONTENT_ENCODING),
            Some(&HeaderValue::from_static("br"))
        );
        assert_eq!(response.headers().get(CACHE_CONTROL), None);
    }

    #[tokio::test]
    async fn a_text_stream_is_not_compressed() {
        let response = answer(site(PkgNames::Hashed), "/api/ask").await;
        assert_eq!(response.headers().get(CONTENT_ENCODING), None);
    }

    #[tokio::test]
    async fn a_pkg_file_gets_the_cache_headers() {
        let response = answer(site(PkgNames::Hashed), "/pkg/site.wasm").await;
        assert_eq!(
            response.headers().get(CACHE_CONTROL),
            Some(&HeaderValue::from_static(FOREVER))
        );
        assert_eq!(
            response.headers().get(VARY),
            Some(&HeaderValue::from_static("accept-encoding"))
        );
    }

    #[tokio::test]
    async fn a_missing_file_gets_no_cache_header() {
        let response = answer(site(PkgNames::Hashed), "/images/missing.webp").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(response.headers().get(CACHE_CONTROL), None);
    }
}
