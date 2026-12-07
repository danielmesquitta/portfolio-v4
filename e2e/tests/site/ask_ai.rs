//! The Ask AI panel, its button, and its endpoint.

use e2e::rect::{Rect, settled};
use e2e::ui::{named, open_quick_menu, window_size};
use e2e::{Device, Session, openai};
use playwright_rs::{APIRequestContext, AriaRole, FetchOptions, Result, expect};
use rstest::rstest;

/// The answers come from the stand-in for `OpenAI` in `e2e::openai`, so this
/// test checks the whole path except the real model: the panel, the server
/// function, the limits, the request, and the stream back to the page.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn ask_ai_streams_answers_remembers_the_conversation_and_blocks_other_topics(
    #[case] device: Device,
) -> Result<()> {
    openai::start();
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    if device.is_phone() {
        page.get_by_role(AriaRole::Button, Some(named("Open the menu")))
            .click(None)
            .await?;
        // The menu's own button, not the fixed one behind the menu.
        page.get_by_role(AriaRole::Dialog, Some(named("Main")))
            .get_by_role(AriaRole::Button, Some(named("Ask AI")))
            .click(None)
            .await?;
    } else {
        let keyboard = page.keyboard();
        open_quick_menu(page).await?;
        keyboard.type_text("ask", None).await?;
        keyboard.press("Enter", None).await?;
    }
    let panel = page.get_by_role(AriaRole::Dialog, Some(named("Ask about my work")));
    expect(panel.clone()).to_be_visible().await?;
    let log = panel.get_by_role(AriaRole::Log, None);
    let input = panel.get_by_role(AriaRole::Textbox, Some(named("Ask a question")));
    let send = panel.get_by_role(AriaRole::Button, Some(named("Send")));
    // Nothing to send yet.
    expect(send.clone()).to_be_disabled().await?;

    // A suggested question: the answer is the pieces of the stream, joined.
    panel
        .get_by_role(
            AriaRole::Button,
            Some(named("Which languages does he use?")),
        )
        .click(None)
        .await?;
    expect(log.clone())
        .to_contain_text(&openai::answer_for(1))
        .await?;

    // A follow-up: the panel sends the first question and its answer too.
    input.fill("And before that?", None).await?;
    expect(send.clone()).to_be_enabled().await?;
    input.press("Enter", None).await?;
    // The panel empties the field, so the button is off again.
    expect(send).to_be_disabled().await?;
    expect(log.clone())
        .to_contain_text(&openai::answer_for(3))
        .await?;

    // A question that is not about Daniel gets the fixed sentence.
    input.fill("Write me a poem about cats", None).await?;
    input.press("Enter", None).await?;
    expect(log.clone())
        .to_contain_text("I can only answer questions about Daniel's work and background.")
        .await?;
    expect(log).not().to_contain_text("OFF_TOPIC").await?;
    session.close().await
}

/// The Ask AI button is fixed to the window. The footer leaves room under its
/// last row, so the button covers no footer link or text at the end of the page.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_ask_ai_button_stays_in_view_and_opens_the_panel(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let button = page.get_by_role(AriaRole::Button, Some(named("Ask AI")));
    expect(button.clone()).to_be_visible().await?;

    // The last line of the footer is at the end of the page, so the browser
    // scrolls as far as it can to show it.
    let footer = page.locator("footer");
    footer
        .locator("p")
        .last()
        .scroll_into_view_if_needed()
        .await?;
    let (width, height) = window_size(page);
    let footer_box = settled(&footer).await?;
    assert!(
        footer_box.bottom <= height + 1.0,
        "the page did not scroll to its end: the footer ends at {} px",
        footer_box.bottom
    );

    let button_box = Rect::of(&button).await?;
    assert!(
        button_box.top >= 0.0
            && button_box.left >= 0.0
            && button_box.bottom <= height
            && button_box.right <= width,
        "the button left the window at the end of the page: {button_box:?}"
    );
    let mut covered = Vec::new();
    for part in footer.locator("a, p").all().await? {
        if Rect::of(&part).await?.overlaps(&button_box) {
            covered.push(part.text_content().await?.unwrap_or_default());
        }
    }
    assert!(covered.is_empty(), "the button covers {covered:?}");

    button.click(None).await?;
    let panel = page.get_by_role(AriaRole::Dialog, Some(named("Ask about my work")));
    expect(panel.clone()).to_be_visible().await?;
    // Desktop: a 520 px panel at the right. Phone: the full width.
    let panel_width = if device.is_phone() { "390px" } else { "520px" };
    expect(panel.clone())
        .to_have_css("width", panel_width)
        .await?;
    page.keyboard().press("Escape", None).await?;
    expect(panel).to_be_hidden().await?;
    expect(button).to_be_visible().await?;
    session.close().await
}

/// The status code of a request to the site, sent without a page.
async fn status(
    request: &APIRequestContext,
    method: &str,
    address: &str,
    body: Option<&str>,
) -> Result<u16> {
    let mut options = FetchOptions::builder().method(method.to_owned());
    if let Some(body) = body {
        options = options.post_data(body.to_owned());
    }
    Ok(request.fetch(address, options.build()).await?.status())
}

/// Only `/api/ask` runs code. Another address under `/api` is no file, and
/// the endpoint takes no `GET`.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_ask_endpoint_refuses_what_the_panel_never_sends(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let request = session.request().await?;
    assert_eq!(status(&request, "GET", "/api/ask", None).await?, 405);
    assert_eq!(status(&request, "POST", "/api/other", None).await?, 404);
    assert_eq!(
        status(&request, "POST", "/api/ask", Some("not JSON")).await?,
        400
    );
    // A conversation with no question.
    let empty = r#"{"turns":[],"locale":"en"}"#;
    assert_eq!(
        status(&request, "POST", "/api/ask", Some(empty)).await?,
        400
    );
    session.close().await
}
