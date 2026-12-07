//! The page in a browser that runs no JavaScript.

use e2e::ui::{expect_headline, named};
use e2e::{Device, Javascript, Session, Settings};
use playwright_rs::{AriaRole, Result, expect, expect_page};
use rstest::rstest;

use crate::PRINCIPLE;

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_page_works_without_javascript(#[case] device: Device) -> Result<()> {
    let settings = Settings::default().javascript(Javascript::Disabled);
    let session = Session::start_with(device, settings).await?;
    let page = session.page();
    page.goto("/pt", None).await?;
    expect_headline(page, "Escalo sistemas").await?;
    // No block waits for a script to show it.
    expect(page.locator("[data-reveal]"))
        .to_have_count(0)
        .await?;
    expect(page.locator(PRINCIPLE).first().locator("h3"))
        .to_have_css("opacity", "1")
        .await?;
    // No script can enable the search button later, so the server sends it
    // enabled. The empty field still blocks the search (`required`).
    expect(
        page.locator("#writing")
            .get_by_role(AriaRole::Button, Some(named("Buscar no LinkedIn"))),
    )
    .to_be_enabled()
    .await?;
    // The language switch is a plain link.
    page.locator("footer")
        .get_by_role(AriaRole::Link, Some(named("English")))
        .click(None)
        .await?;
    expect_page(page).to_have_url_regex("/en$").await?;
    expect_headline(page, "I scale systems").await?;
    session.close().await
}
