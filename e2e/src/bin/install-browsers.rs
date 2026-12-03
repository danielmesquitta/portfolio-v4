//! Installs the Chromium that the browser tests use (`make e2e-setup`).
//!
//! The browser version must match the Playwright driver that `playwright-rs`
//! bundles, so this uses the driver's own installer instead of a system Chrome.
//!
//! With `--with-deps` (`make e2e-setup-deps`), it also installs the system
//! libraries that Chromium needs. That step runs the system package manager
//! with `sudo`, so it is for CI and for a new Linux machine.

/// The argument that also installs the system libraries of the browser.
const WITH_DEPS: &str = "--with-deps";

#[tokio::main]
async fn main() -> playwright_rs::Result<()> {
    let browsers = Some(["chromium"].as_slice());
    if std::env::args().any(|argument| argument == WITH_DEPS) {
        playwright_rs::install_browsers_with_deps(browsers).await
    } else {
        playwright_rs::install_browsers(browsers).await
    }
}
