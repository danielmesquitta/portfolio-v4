//! Writes the site as files that Cloudflare can serve without any code.
//!
//! `cargo leptos build` already writes the WebAssembly, the JS, the CSS, and
//! the files of `public/` into the site folder (`target/site`). [`export`]
//! adds what the server would make for each request:
//!
//! - One HTML file for each page. It sends the address of the page through
//!   the same router that the dev server uses, inside this process, and
//!   writes the answer to a file.
//! - `_headers`: how long a browser may keep each file (see `headers`).
//! - `.assetsignore`: the files in the folder that Cloudflare must not publish.
//!
//! A page file holds what the server knew at build time. So the date on the
//! page is the date of the build, and the page cannot depend on the request:
//! a script in the page picks the language at `/` and the shortcut hint
//! (`BOOT_SCRIPT` in `src/app.rs`).

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::Body;
use axum::http::header::{ACCEPT, LOCATION};
use axum::http::{Request, StatusCode};
use leptos::prelude::LeptosOptions;
use tower::ServiceExt;

use super::headers::{PkgNames, headers_file, is_icon};

/// One page to write: the address to render, the file in the site folder,
/// and the status the render must have.
#[derive(Clone, Copy, Debug)]
struct Page {
    path: &'static str,
    file: &'static str,
    status: StatusCode,
}

const fn page(path: &'static str, file: &'static str) -> Page {
    Page {
        path,
        file,
        status: StatusCode::OK,
    }
}

/// A "not found" page. Cloudflare answers an unknown address with the nearest
/// `404.html`: the one in the same folder, or else in a folder above. So
/// `/pt/anything` gets the Portuguese page.
const fn not_found(path: &'static str, file: &'static str) -> Page {
    Page {
        path,
        file,
        status: StatusCode::NOT_FOUND,
    }
}

/// Every page of the site. Cloudflare serves `pt.html` at `/pt`.
const PAGES: [Page; 7] = [
    page("/", "index.html"),
    page("/en", "en.html"),
    page("/pt", "pt.html"),
    page("/es", "es.html"),
    not_found("/404", "404.html"),
    not_found("/pt/404", "pt/404.html"),
    not_found("/es/404", "es/404.html"),
];

/// The files in the site folder that Cloudflare must not publish:
///
/// - The compressed copies that a release build writes next to each file.
///   Cloudflare compresses a file itself. `make size` still reads the copies.
/// - The TypeScript type files that wasm-bindgen writes. No page loads them.
const ASSETS_IGNORE: &str = "*.br\n*.gz\npkg/*.ts\n";

/// Why the export stopped.
#[derive(Debug)]
pub struct ExportError(Problem);

#[derive(Debug)]
enum Problem {
    /// A page rendered with another status than its [`Page`] names.
    Status {
        path: &'static str,
        expected: StatusCode,
        found: StatusCode,
    },
    /// A page sent the browser to another address. A file cannot do that.
    Redirect { path: &'static str, target: String },
    /// The router gave no body for a page.
    Render {
        path: &'static str,
        source: axum::Error,
    },
    /// A file or folder could not be read or written.
    File {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Problem::Status {
                path,
                expected,
                found,
            } => write!(
                f,
                "the page {path} rendered with status {found}, not {expected}"
            ),
            Problem::Redirect { path, target } => {
                write!(f, "the page {path} redirects to {target}")
            }
            Problem::Render { path, source } => {
                write!(f, "the page {path} did not render: {source}")
            }
            Problem::File { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl Error for ExportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0 {
            Problem::Status { .. } | Problem::Redirect { .. } => None,
            Problem::Render { source, .. } => Some(source),
            Problem::File { source, .. } => Some(source),
        }
    }
}

/// Writes the pages, `_headers`, and `.assetsignore` into the site folder of
/// `options`.
///
/// `router` is the router of the dev server. Run this after
/// `cargo leptos build`, which fills the site folder: the pages link to the
/// files in it.
///
/// # Errors
///
/// Returns an error when a page redirects or renders with an unexpected
/// status, or a file cannot be written.
pub async fn export(router: Router, options: &LeptosOptions) -> Result<(), ExportError> {
    let site_root = Path::new(options.site_root.as_ref());
    write_pages(&router, site_root).await?;
    write_site_settings(site_root, PkgNames::of(options))
}

/// Renders every page of [`PAGES`] and writes it into `site_root`.
async fn write_pages(router: &Router, site_root: &Path) -> Result<(), ExportError> {
    for page in PAGES {
        let html = render(router, page).await?;
        write(&site_root.join(page.file), &html)?;
    }
    Ok(())
}

/// Asks `router` for one page, as a browser with no cookie and no language.
async fn render(router: &Router, page: Page) -> Result<Vec<u8>, ExportError> {
    let request = Request::builder()
        .uri(page.path)
        // Leptos answers a redirect with a redirect status only when the
        // request asks for a page.
        .header(ACCEPT, "text/html")
        .body(Body::empty())
        .expect("a page path is a valid address");
    let response = router
        .clone()
        .oneshot(request)
        .await
        .expect("the router answers every request");
    // Leptos can also name the new address next to status 200.
    if let Some(target) = response.headers().get(LOCATION) {
        return Err(ExportError(Problem::Redirect {
            path: page.path,
            target: String::from_utf8_lossy(target.as_bytes()).into_owned(),
        }));
    }
    if response.status() != page.status {
        return Err(ExportError(Problem::Status {
            path: page.path,
            expected: page.status,
            found: response.status(),
        }));
    }
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .map_err(|source| {
            ExportError(Problem::Render {
                path: page.path,
                source,
            })
        })?;
    Ok(body.to_vec())
}

/// Writes `_headers` and `.assetsignore` into `site_root`.
fn write_site_settings(site_root: &Path, names: PkgNames) -> Result<(), ExportError> {
    let file_error = |source| {
        ExportError(Problem::File {
            path: site_root.to_owned(),
            source,
        })
    };
    let mut icons = Vec::new();
    for entry in std::fs::read_dir(site_root).map_err(file_error)? {
        let name = entry.map_err(file_error)?.file_name();
        if let Some(name) = name.to_str().filter(|name| is_icon(name)) {
            icons.push(name.to_owned());
        }
    }
    // The folder gives the files in any order, and the file should be the
    // same after every build.
    icons.sort();

    write(
        &site_root.join("_headers"),
        headers_file(names, &icons).as_bytes(),
    )?;
    write(&site_root.join(".assetsignore"), ASSETS_IGNORE.as_bytes())
}

/// Writes a file, and makes its folder first when there is none.
fn write(path: &Path, content: &[u8]) -> Result<(), ExportError> {
    let file_error = |source| {
        ExportError(Problem::File {
            path: path.to_owned(),
            source,
        })
    };
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(file_error)?;
    }
    std::fs::write(path, content).map_err(file_error)
}

#[cfg(test)]
mod tests {
    use axum::response::{Html, IntoResponse, Redirect};
    use axum::routing::get;

    use super::*;

    /// A new, empty folder for one test. The test removes it at its end.
    fn test_folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("portfolio-v4-export-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the temp folder is writable");
        folder
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    /// A small site: each page answers with its own path, and every other
    /// address is "not found" in the language of its prefix.
    fn site() -> Router {
        let page = |text: &'static str| get(move || async move { Html(text) });
        Router::new()
            .route("/", page("home"))
            .route("/en", page("home en"))
            .route("/pt", page("home pt"))
            .route("/es", page("home es"))
            .fallback(|request: Request<Body>| async move {
                let text = format!("not found {}", request.uri().path());
                (StatusCode::NOT_FOUND, Html(text)).into_response()
            })
    }

    #[tokio::test]
    async fn each_page_becomes_a_file() {
        let folder = test_folder("pages");
        write_pages(&site(), &folder)
            .await
            .expect("the small site exports");

        assert_eq!(read(&folder.join("index.html")), "home");
        assert_eq!(read(&folder.join("pt.html")), "home pt");
        assert_eq!(read(&folder.join("es.html")), "home es");
        assert_eq!(read(&folder.join("en.html")), "home en");
        assert_eq!(read(&folder.join("404.html")), "not found /404");
        assert_eq!(read(&folder.join("pt/404.html")), "not found /pt/404");
        assert_eq!(read(&folder.join("es/404.html")), "not found /es/404");
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    #[tokio::test]
    async fn a_page_that_redirects_stops_the_export() {
        let folder = test_folder("redirect");
        let redirects = Router::new()
            .route("/", get(|| async { Redirect::temporary("/pt") }))
            .fallback(|| async { StatusCode::NOT_FOUND });
        let error = write_pages(&redirects, &folder)
            .await
            .expect_err("a redirect is not a page");
        assert_eq!(error.to_string(), "the page / redirects to /pt");
        assert!(
            !folder.join("index.html").exists(),
            "the redirect was written as a page"
        );
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    #[tokio::test]
    async fn a_page_with_another_status_stops_the_export() {
        let folder = test_folder("status");
        let broken = Router::new().fallback(|| async { StatusCode::INTERNAL_SERVER_ERROR });
        let error = write_pages(&broken, &folder)
            .await
            .expect_err("status 500 is not a page");
        assert_eq!(
            error.to_string(),
            "the page / rendered with status 500 Internal Server Error, not 200 OK"
        );
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    /// Leptos answers this way when the request does not ask for a page.
    #[tokio::test]
    async fn a_new_address_next_to_status_200_stops_the_export() {
        let folder = test_folder("location");
        let redirects = Router::new()
            .route("/", get(|| async { ([(LOCATION, "/es")], Html("home")) }))
            .fallback(|| async { StatusCode::NOT_FOUND });
        let error = write_pages(&redirects, &folder)
            .await
            .expect_err("a page with a new address is not a page");
        assert_eq!(error.to_string(), "the page / redirects to /es");
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    #[tokio::test]
    async fn the_export_asks_for_a_page() {
        let folder = test_folder("accept");
        let echo = Router::new().fallback(|request: Request<Body>| async move {
            let accept = request.headers().get(ACCEPT).cloned();
            let status = if request.uri().path().ends_with("404") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::OK
            };
            (
                status,
                accept.map_or_else(String::new, |value| {
                    String::from_utf8_lossy(value.as_bytes()).into_owned()
                }),
            )
        });
        write_pages(&echo, &folder).await.expect("the site exports");
        assert_eq!(read(&folder.join("index.html")), "text/html");
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    #[test]
    fn the_site_settings_name_the_icons_of_the_folder() {
        let folder = test_folder("settings");
        for file in ["favicon.ico", "apple-touch-icon.png", "index.html"] {
            std::fs::write(folder.join(file), "").expect("the temp folder is writable");
        }
        write_site_settings(&folder, PkgNames::Hashed).expect("the settings are written");

        let headers = read(&folder.join("_headers"));
        let patterns: Vec<&str> = headers
            .lines()
            .filter(|line| line.starts_with('/'))
            .collect();
        assert_eq!(
            patterns,
            [
                "/pkg/*",
                "/fonts/*",
                "/images/*",
                "/apple-touch-icon.png",
                "/favicon.ico"
            ]
        );
        assert_eq!(read(&folder.join(".assetsignore")), ASSETS_IGNORE);
        std::fs::remove_dir_all(folder).expect("the temp folder can be removed");
    }

    #[test]
    fn a_missing_site_folder_is_an_error_with_its_path() {
        let missing = std::env::temp_dir().join("portfolio-v4-export-no-such-folder");
        let error =
            write_site_settings(&missing, PkgNames::Plain).expect_err("the folder does not exist");
        assert!(
            error
                .to_string()
                .contains("portfolio-v4-export-no-such-folder"),
            "{error}"
        );
        assert!(error.source().is_some(), "the cause is kept");
    }
}
