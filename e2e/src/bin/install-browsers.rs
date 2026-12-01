//! Installs the Chromium that the browser tests use (`make e2e-setup`).
//!
//! The browser version must match the Playwright driver that `playwright-rs`
//! bundles, so this uses the driver's own installer instead of a system Chrome.

#[tokio::main]
async fn main() -> playwright_rs::Result<()> {
    playwright_rs::install_browsers(Some(&["chromium"])).await
}
