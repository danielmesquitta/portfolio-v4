//! The navigation, the menus, the links, and the buttons of the home page.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use e2e::rect::settled;
use e2e::ui::{named, window_size};
use e2e::{Device, Session, Settings};
use playwright_rs::{AriaRole, FulfillOptions, Page, Result, Viewport, expect, expect_page};
use rstest::rstest;

#[rstest]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_phone_menu_opens_and_a_link_closes_it_and_goes_to_the_section(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    page.get_by_role(AriaRole::Button, Some(named("Open the menu")))
        .click(None)
        .await?;
    let menu = page.get_by_role(AriaRole::Dialog, Some(named("Main")));
    expect(menu.clone()).to_be_visible().await?;
    menu.get_by_role(AriaRole::Link, Some(named("Work")))
        .click(None)
        .await?;
    expect(menu).to_be_hidden().await?;
    expect_page(page).to_have_url_regex("#work$").await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_carousel_moves_one_card_at_a_time(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let writing = page.locator("#writing");
    writing.scroll_into_view_if_needed().await?;
    // The phone shows one card, the desktop three.
    let (start, next) = if device.is_phone() {
        ("1 of 6", "2 of 6")
    } else {
        ("1–3 of 6", "2–4 of 6")
    };
    expect(writing.get_by_text(start, false))
        .to_be_visible()
        .await?;
    writing
        .get_by_role(AriaRole::Button, Some(named("Next posts")))
        .click(None)
        .await?;
    expect(writing.get_by_text(next, false))
        .to_be_visible()
        .await?;
    session.close().await
}

/// The post cards scroll only sideways. If the track could scroll up and down,
/// even by 1 px, a phone would send a vertical swipe on a card to the track,
/// and the page would not scroll. The test reads the style and not the scroll
/// height, because the extra pixel depends on the screen width.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_post_cards_never_scroll_up_and_down(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    expect(page.locator("#writing ul").first())
        .to_have_css_regex("overflow-y", "^(hidden|clip)$")
        .await?;
    session.close().await
}

/// The address and the `Referer` header of each page that a tab asked for.
type Requests = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// How long the test waits for the search tabs to ask for their page.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(5);

/// The search bar under the cards opens LinkedIn's search in a new tab, with a
/// filter that keeps only Daniel's posts. The tab sends no `Referer`: the page
/// opens it with `noreferrer`, which also means `noopener`.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_post_search_opens_linkedin_in_a_new_tab(#[case] device: Device) -> Result<()> {
    const SEARCH: &str = "https://www.linkedin.com/search/results/content/";
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let search = page.locator("#writing").get_by_role(AriaRole::Search, None);
    let field = search.get_by_role(
        AriaRole::Textbox,
        Some(named("Search my posts on LinkedIn")),
    );
    let button = search.get_by_role(AriaRole::Button, Some(named("Search on LinkedIn")));
    // Nothing to search for yet.
    expect(button.clone()).to_be_disabled().await?;
    // The line under the bar says how to search.
    expect(page.locator("#writing").get_by_text("Use a keyword", false))
        .to_be_visible()
        .await?;
    // Without JavaScript, the form itself goes to LinkedIn.
    expect(search.clone())
        .to_have_attribute("action", SEARCH)
        .await?;
    expect(search).to_have_attribute("target", "_blank").await?;

    // Answer every request to LinkedIn with an empty page, so the test loads
    // nothing from there, and note its address and its `Referer`.
    let opened: Requests = Arc::default();
    page.context()?
        .route("https://www.linkedin.com/**", {
            let opened = Arc::clone(&opened);
            move |route| {
                let opened = Arc::clone(&opened);
                async move {
                    let request = route.request();
                    let referer = request.header_value("referer").await?;
                    opened
                        .lock()
                        .expect("no test thread panics with the lock")
                        .push((request.url(), referer));
                    route
                        .fulfill(
                            FulfillOptions::builder()
                                .status(200)
                                .body_string("")
                                .build(),
                        )
                        .await
                }
            }
        })
        .await?;

    field.fill("rate limiting", None).await?;
    expect(button.clone()).to_be_enabled().await?;
    button.click(None).await?;
    field.press("Enter", None).await?;
    let opened = tokio::time::timeout(SEARCH_TIMEOUT, async {
        loop {
            let opened = opened
                .lock()
                .expect("no test thread panics with the lock")
                .clone();
            if opened.len() >= 2 {
                return opened;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("the button and the Enter key each open a tab");

    let address = format!(
        "{SEARCH}?keywords=rate%20limiting&origin=FACETED_SEARCH\
         &fromMember=%5B%22ACoAAC8LPFIBVgunf77t7edV6htZvpGL11bjvE8%22%5D"
    );
    let tab = (address, None);
    assert_eq!(opened, [tab.clone(), tab], "the button and the Enter key");
    // The search opened new tabs, so this page stays where it was.
    expect_page(page)
        .to_have_url_regex("^https?://[^/]+/$")
        .await?;
    session.close().await
}

/// Desktop only: the phone pill has no section links.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_navigation_marks_the_section_in_view(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    // Chromium scrolls the section to the middle of the window, where the
    // navigation looks for the current section.
    page.locator("#education")
        .scroll_into_view_if_needed()
        .await?;
    expect(
        page.locator("header")
            .get_by_role(AriaRole::Link, Some(named("Education"))),
    )
    .to_have_attribute("aria-current", "location")
    .await?;
    // The blue square shows once it has a place under the link.
    let marker = page.locator(".nav-marker");
    expect(marker.clone())
        .to_have_attribute("data-on", "")
        .await?;
    expect(marker).to_have_css("opacity", "1").await?;
    session.close().await
}

/// A pinned work card needs a window 768 px tall. In a shorter one the next
/// card would cover its last rows, so the cards are a normal list there.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_work_cards_pin_only_in_a_tall_window(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let first_card = page.locator(".deck > li").first();
    expect(first_card.clone())
        .to_have_css("position", "sticky")
        .await?;
    // A 1366 × 768 laptop, minus the browser's own bars.
    page.set_viewport_size(Viewport {
        width: 1366,
        height: 650,
    })
    .await?;
    expect(first_card).to_have_css("position", "static").await?;
    session.close().await
}

/// The image panel of a work card is a link to the company.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn each_work_card_opens_its_company_in_a_new_tab(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let companies = [
        ("Reddit", "https://www.reddit.com/"),
        ("Sword Health", "https://sword.com/"),
        (
            "Moss Earth",
            "https://www.linkedin.com/company/moss-earth/home/",
        ),
        ("Flow Lab", "https://www.flowlabtech.com.br/"),
    ];
    for (name, url) in companies {
        let link = page.get_by_role(
            AriaRole::Link,
            Some(named(&format!("Open {name} in a new tab"))),
        );
        expect(link.clone()).to_have_attribute("href", url).await?;
        expect(link.clone())
            .to_have_attribute("target", "_blank")
            .await?;
        expect(link)
            .to_have_attribute("rel", "noopener noreferrer")
            .await?;
    }
    session.close().await
}

/// Turns the mouse wheel over the middle of the window: down for a positive
/// `y`, up for a negative one.
async fn scroll_by(page: &Page, y: f64) -> Result<()> {
    let (width, height) = window_size(page);
    let mouse = page.mouse();
    mouse.move_to(width / 2.0, height / 2.0, None).await?;
    mouse.wheel(0.0, y).await
}

/// Whether the navigation pill is inside the window, once its slide has ended.
async fn pill_in_window(page: &Page) -> Result<bool> {
    let (_, height) = window_size(page);
    Ok(settled(&page.locator("header nav").first()).await?.top < height)
}

/// Phone only: the desktop pill stays at the top.
#[rstest]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_phone_bar_hides_on_a_scroll_down_and_returns_on_a_scroll_up(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let hidden_bar = page.locator("header[data-hidden]");
    assert!(
        pill_in_window(page).await?,
        "no pill at the top of the page"
    );

    scroll_by(page, 1200.0).await?;
    expect(hidden_bar.clone()).to_have_count(1).await?;
    assert!(
        !pill_in_window(page).await?,
        "the pill stayed after a scroll down"
    );

    scroll_by(page, -100.0).await?;
    expect(hidden_bar).to_have_count(0).await?;
    assert!(
        pill_in_window(page).await?,
        "the pill stayed away after a scroll up"
    );
    session.close().await
}

/// A pill button gets the same focus outline as a link: solid, 2 px, 2 px away,
/// and no ring around it.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn a_pill_button_shows_the_focus_outline(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    // A key press first, so the browser shows focus as it does for a keyboard.
    page.keyboard().press("Tab", None).await?;
    let button = page
        .locator("#top")
        .get_by_role(AriaRole::Link, Some(named("Resume")));
    button.focus().await?;
    // The button has a transition, so each check waits for the final value.
    expect(button.clone())
        .to_have_css("outline-style", "solid")
        .await?;
    expect(button.clone())
        .to_have_css("outline-width", "2px")
        .await?;
    expect(button.clone())
        .to_have_css("outline-offset", "2px")
        .await?;
    session.close().await
}

/// Playwright's desktop Chrome says it runs on Windows, where the quick menu
/// opens with Ctrl+K, not ⌘K. The page holds both hints and shows one.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_shortcut_hint_names_the_control_key_on_windows(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let hint = page.locator("header kbd");
    expect(hint.clone()).to_contain_text_regex("Ctrl K").await?;
    expect(hint.locator(".shortcut-other"))
        .to_be_visible()
        .await?;
    expect(hint.locator(".shortcut-apple svg"))
        .to_be_hidden()
        .await?;
    session.close().await
}

/// A Mac has the Command key, so the hint shows its sign and the letter.
#[tokio::test]
async fn the_shortcut_hint_names_the_command_key_on_a_mac() -> Result<()> {
    let mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 \
               (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    let session = Session::start_with(Device::Desktop, Settings::default().user_agent(mac)).await?;
    let page = session.page();
    session.open("/").await?;
    let hint = page.locator("header kbd");
    expect(hint.locator(".shortcut-apple svg"))
        .to_be_visible()
        .await?;
    expect(hint.locator(".shortcut-other"))
        .to_be_hidden()
        .await?;
    // The same on a page that is not the home page.
    page.goto("/no-such-page", None).await?;
    expect(page.locator("html[data-apple]"))
        .to_have_count(1)
        .await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_contact_section_shows_the_email_address_and_copies_it(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let contact = page.locator("#contact");
    expect(contact.get_by_text("@gmail.com", false))
        .to_be_visible()
        .await?;
    contact
        .get_by_role(AriaRole::Button, Some(named("Copy email address")))
        .click(None)
        .await?;
    expect(contact.get_by_text("Email address copied", false))
        .to_be_visible()
        .await?;
    session.close().await
}
