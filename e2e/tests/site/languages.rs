//! The addresses of the three languages, the language switch, and the
//! redirect at `/`.

use std::time::SystemTime;

use e2e::ui::{expect_headline, named};
use e2e::{Device, Session, Settings, utc_year};
use playwright_rs::{AriaRole, Result, expect, expect_page};
use rstest::rstest;

#[rstest]
#[case::root("/", "en", "I scale systems")]
#[case::english("/en", "en", "I scale systems")]
#[case::portuguese("/pt", "pt", "Escalo sistemas")]
#[case::spanish("/es", "es", "Escalo sistemas")]
#[tokio::test]
async fn each_address_shows_its_language(
    #[values(Device::Desktop, Device::Phone)] device: Device,
    #[case] path: &str,
    #[case] lang: &str,
    #[case] headline: &str,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open(path).await?;
    expect(page.locator("html"))
        .to_have_attribute("lang", lang)
        .await?;
    expect_headline(page, headline).await?;
    session.close().await
}

/// The build computes the years of experience and the copyright year from
/// today's date. The checks run after hydration, so they also prove that the
/// browser keeps the server's numbers.
#[rstest]
#[case::english("/", r"For \d+\+ years")]
#[case::portuguese("/pt", r"Há mais de \d+ anos")]
#[case::spanish("/es", r"Desde hace más de \d+ años")]
#[tokio::test]
async fn the_tagline_and_the_footer_use_todays_date(
    #[case] path: &str,
    #[case] tagline: &str,
) -> Result<()> {
    let session = Session::start(Device::Desktop).await?;
    let page = session.page();
    session.open(path).await?;
    expect(page.locator("#top"))
        .to_contain_text_regex(tagline)
        .await?;
    let year = utc_year(SystemTime::now());
    expect(page.locator("footer"))
        .to_contain_text(&format!("© {year} Daniel Mesquita"))
        .await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_language_switch_changes_the_text_and_the_address(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    // Desktop has the languages in the navigation pill. A phone has them in
    // its menu, which stays open while the language changes.
    let switch = if device.is_phone() {
        page.get_by_role(AriaRole::Button, Some(named("Open the menu")))
            .click(None)
            .await?;
        page.locator("dialog[open]")
    } else {
        page.locator("header")
    };

    switch
        .get_by_role(AriaRole::Link, Some(named("Português")))
        .click(None)
        .await?;
    expect_page(page).to_have_url_regex("/pt$").await?;
    expect_headline(page, "Escalo sistemas").await?;

    switch
        .get_by_role(AriaRole::Link, Some(named("English")))
        .click(None)
        .await?;
    expect_page(page).to_have_url_regex("/$").await?;
    expect_headline(page, "I scale systems").await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn a_portuguese_browser_goes_from_root_to_pt(#[case] device: Device) -> Result<()> {
    let session = Session::start_with(device, Settings::default().locale("pt-BR")).await?;
    let page = session.page();
    session.open("/").await?;
    expect_page(page).to_have_url_regex("/pt$").await?;
    expect_headline(page, "Escalo sistemas").await?;
    session.close().await
}

/// The language cookie of `leptos_i18n`, as a visitor has it after a click on
/// the language switch.
const LANGUAGE_COOKIE: &str = "i18n_pref_locale";

/// The cookie holds the language a visitor picked, so it wins over the
/// language of the browser.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_language_cookie_wins_over_the_browser_language(#[case] device: Device) -> Result<()> {
    let session = Session::start_with(device, Settings::default().locale("pt-BR")).await?;
    let page = session.page();

    session.set_cookie(LANGUAGE_COOKIE, "es").await?;
    session.open("/").await?;
    expect_page(page).to_have_url_regex("/es$").await?;
    expect(page.locator("html"))
        .to_have_attribute("lang", "es")
        .await?;

    session.set_cookie(LANGUAGE_COOKIE, "en").await?;
    session.open("/").await?;
    expect_page(page)
        .to_have_url_regex("^https?://[^/]+/$")
        .await?;
    expect_headline(page, "I scale systems").await?;
    session.close().await
}

/// A browser whose first language the site lacks gets the first one it has.
#[tokio::test]
async fn a_browser_with_no_language_of_the_site_stays_in_english() -> Result<()> {
    let session = Session::start_with(Device::Desktop, Settings::default().locale("fr-FR")).await?;
    let page = session.page();
    session.open("/").await?;
    expect_page(page)
        .to_have_url_regex("^https?://[^/]+/$")
        .await?;
    expect_headline(page, "I scale systems").await?;
    session.close().await
}

/// The redirect keeps the rest of the address, so a link to a section of the
/// home page still lands on that section.
#[tokio::test]
async fn the_redirect_at_root_keeps_the_fragment() -> Result<()> {
    let session = Session::start_with(Device::Desktop, Settings::default().locale("es-ES")).await?;
    let page = session.page();
    session.open("/#work").await?;
    expect_page(page).to_have_url_regex("/es#work$").await?;
    session.close().await
}
