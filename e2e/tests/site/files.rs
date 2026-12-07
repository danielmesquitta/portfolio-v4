//! The headers that the site sends with its files.

use e2e::{Device, Session};
use playwright_rs::{APIRequestContext, Result};
use rstest::rstest;

/// The `Cache-Control` header that the site sends for `address`.
async fn cache_control(request: &APIRequestContext, address: &str) -> Result<String> {
    let response = request.get(address, None).await?;
    Ok(response
        .headers()
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("cache-control"))
        .map_or_default(|(_, value)| value.clone()))
}

/// The export writes these rules into the `_headers` file, and Cloudflare
/// applies them (`src/server/headers.rs`).
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn a_browser_may_keep_the_files_but_not_the_pages(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let request = session.request().await?;

    let stylesheet = page
        .locator("link#leptos")
        .get_attribute("href")
        .await?
        .expect("the stylesheet link has an address");
    let policy = cache_control(&request, &stylesheet).await?;
    // A release build puts a hash into the name: `portfolio-v4.<hash>.css`.
    if stylesheet.matches('.').count() > 1 {
        assert!(policy.contains("immutable"), "{stylesheet}: {policy}");
    } else {
        assert_eq!(policy, "no-cache", "{stylesheet}");
    }

    let font = cache_control(&request, "/fonts/barlow-latin-400-normal.woff2").await?;
    assert!(font.contains("max-age=86400"), "a font: {font}");
    let icon = cache_control(&request, "/favicon.ico").await?;
    assert!(icon.contains("max-age=86400"), "an icon: {icon}");

    for address in ["/", "/pt"] {
        let policy = cache_control(&request, address).await?;
        assert!(
            !policy.contains("immutable") && !policy.contains("max-age=86400"),
            "the page {address}: {policy}"
        );
    }
    session.close().await
}
