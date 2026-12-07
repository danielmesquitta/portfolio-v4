//! The "not found" page and its terminal.

use std::sync::Arc;
use std::time::Duration;

use e2e::rect::{Rect, settled};
use e2e::ui::{drag, expect_headline, named, open_quick_menu, title_bar_grip};
use e2e::{Device, Session, base_url};
use playwright_rs::{
    AriaRole, FulfillOptions, Locator, Page, Result, Viewport, expect, expect_page,
};
use rstest::rstest;
use tokio::sync::Notify;

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn an_unknown_address_answers_404(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    let response = page.goto("/no-such-page", None).await?;
    assert_eq!(
        response.map(|r| r.status()),
        Some(404),
        "status of /no-such-page"
    );
    expect_headline(page, "No such").await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn a_404_under_pt_is_in_portuguese(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    let response = page.goto("/pt/nada", None).await?;
    assert_eq!(
        response.map(|r| r.status()),
        Some(404),
        "status of /pt/nada"
    );
    expect(page.locator("html"))
        .to_have_attribute("lang", "pt")
        .await?;
    expect_headline(page, "Nada").await?;
    expect(page.get_by_text("O endereço que você abriu não existe neste site.", false))
        .to_be_visible()
        .await?;
    session.close().await
}

/// The exported page is one file for every unknown address, so the browser
/// adds the address once the page is interactive.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_404_terminal_prints_the_address_that_was_opened(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/blog/caf%C3%A9").await?;
    let main = page.locator("main");
    expect(main.clone())
        .to_contain_text("cd /blog/café")
        .await?;
    expect(main)
        .to_contain_text("cd: no such page: /blog/café")
        .await?;
    session.close().await
}

#[rstest]
#[case::english("/no-such-page", "work", "/#work")]
#[case::english_home("/no-such-page", "home", "/#top")]
#[case::portuguese("/pt/nada", "trabalho", "/pt#work")]
#[case::spanish("/es/nada", "sobre mí", "/es#about")]
#[tokio::test]
async fn the_404_terminal_lists_the_sections_as_links(
    #[values(Device::Desktop, Device::Phone)] device: Device,
    #[case] path: &str,
    #[case] name: &str,
    #[case] href: &str,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open(path).await?;
    // The list, not all of `main`: the name "home" is also in the button
    // "Go to the home page".
    let link = page
        .locator("main ul")
        .get_by_role(AriaRole::Link, Some(named(name)));
    expect(link.clone()).to_be_visible().await?;
    expect(link).to_have_attribute("href", href).await?;
    session.close().await
}

/// The terminal of the "not found" page. It is part of the page, not a dialog.
fn page_terminal(page: &Page) -> Locator {
    page.get_by_role(AriaRole::Region, Some(named("Terminal")))
}

/// The command line of the terminal of the "not found" page: its only text
/// field. Its name follows the language of the page, so the role alone finds
/// it.
fn page_terminal_input(page: &Page) -> Locator {
    page_terminal(page).get_by_role(AriaRole::Textbox, None)
}

/// The lines that the commands printed in the terminal of the "not found"
/// page.
fn page_terminal_log(page: &Page) -> Locator {
    page_terminal(page).locator("[role=log]")
}

/// Types a command in the terminal of the "not found" page and runs it.
async fn run_in_page_terminal(page: &Page, command: &str) -> Result<()> {
    let input = page_terminal_input(page);
    input.fill(command, None).await?;
    input.press("Enter", None).await
}

/// The box of the terminal window of the "not found" page.
async fn page_terminal_box(page: &Page) -> Result<Rect> {
    Rect::of(&page.locator("section.page-window")).await
}

/// Waits until the open animation of the terminal of the "not found" page has
/// ended, so that the window has its final size. It also waits for the
/// animation of the box around the window: on page load that box rises 12 px
/// into place (`rise-in`), and the window moves with it.
async fn page_terminal_is_open(page: &Page) -> Result<()> {
    expect(page_terminal(page)).to_be_visible().await?;
    expect(page_terminal(page))
        .to_have_css("scale", "none")
        .await?;
    let place = page.locator("div.intro:has(> section.page-window)");
    expect(place.clone())
        .to_have_css("translate", "none")
        .await?;
    expect(place).to_have_css("opacity", "1").await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_404_terminal_starts_open_with_the_focus_and_no_dark_layer(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    expect(page_terminal(page)).to_be_visible().await?;
    expect(page_terminal_input(page)).to_be_focused().await?;
    expect(page_terminal_input(page))
        .to_have_attribute("aria-label", "Command")
        .await?;
    expect(page_terminal_input(page))
        .to_have_attribute("placeholder", "cd work")
        .await?;
    // The terminal is open, so the button that opens it does not show.
    expect(page.get_by_role(AriaRole::Button, Some(named("Open terminal"))))
        .to_be_hidden()
        .await?;
    // No dialog is open, so the page has no dark layer and takes clicks.
    expect(page.locator("dialog[open]"))
        .to_have_count(0)
        .await?;
    page.get_by_role(AriaRole::Link, Some(named("Go to the home page")))
        .click(None)
        .await?;
    expect_page(page).to_have_url_regex("/$").await?;
    session.close().await
}

#[rstest]
#[case::english("/no-such-page", "work", "/#work$")]
#[case::english_cd("/no-such-page", "cd home", "/#top$")]
#[case::portuguese_without_accents("/pt/nada", "cd formacao", "/pt#education$")]
#[case::spanish_two_words("/es/nada", "Sobre Mí", "/es#about$")]
#[tokio::test]
async fn a_page_name_in_the_404_terminal_opens_that_section(
    #[values(Device::Desktop, Device::Phone)] device: Device,
    #[case] path: &str,
    #[case] command: &str,
    #[case] address: &str,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open(path).await?;
    run_in_page_terminal(page, command).await?;
    expect_page(page).to_have_url_regex(address).await?;
    session.close().await
}

/// How long the test waits for the browser to ask for the next page.
const NAVIGATION_TIMEOUT: Duration = Duration::from_secs(10);

/// While the browser loads the page that a command opens, the terminal must
/// look as the visitor left it: the command in the command line, and no new
/// line. An empty command line would show its hint (`cd work`) for a moment.
///
/// The test answers the request for the home page with "204 No Content", so
/// the browser stays on this page, and the test sees the terminal as the
/// command left it. (Playwright cannot read the page while a navigation is
/// still pending: it waits for the navigation first.)
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn a_command_that_opens_a_page_stays_in_the_404_command_line(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;

    let asked = Arc::new(Notify::new());
    page.route(&format!("{}/", base_url()), {
        let asked = Arc::clone(&asked);
        move |route| {
            let asked = Arc::clone(&asked);
            async move {
                asked.notify_one();
                route
                    .fulfill(FulfillOptions::builder().status(204).build())
                    .await
            }
        }
    })
    .await?;

    run_in_page_terminal(page, "cd about").await?;
    tokio::time::timeout(NAVIGATION_TIMEOUT, asked.notified())
        .await
        .expect("the command asks for the home page");
    expect_page(page)
        .to_have_url_regex("/no-such-page$")
        .await?;
    expect(page_terminal_input(page))
        .to_have_value("cd about")
        .await?;
    expect(page_terminal_log(page)).to_have_text("").await?;
    session.close().await
}

/// Where the top of the section with this id is in the window, in pixels,
/// once the page has stopped scrolling. Waits up to 5 seconds for the section
/// to come near the top: the page loads, and then it scrolls. "Near" allows
/// for the text above the section, which can change its height a little when
/// the fonts arrive.
async fn section_top(page: &Page, id: &str) -> Result<f64> {
    let section = page.locator(format!("#{id}"));
    // The section has no box until the new page has it, so the top is far
    // away until then.
    let top = || async {
        Ok::<f64, playwright_rs::Error>(
            section
                .bounding_box()
                .await?
                .map_or(f64::INFINITY, |bounds| bounds.y),
        )
    };
    let mut last = top().await?;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let now = top().await?;
        if (now - last).abs() < 0.5 && (-100.0..200.0).contains(&now) {
            break;
        }
        last = now;
    }
    Ok(last)
}

/// A link or a command of the "not found" page loads the home page. The
/// browser must then also scroll to the section in the address.
#[rstest]
#[case::link(HowToOpen::Link)]
#[case::command(HowToOpen::Command)]
#[case::navigation(HowToOpen::Navigation)]
#[tokio::test]
async fn a_section_opened_from_the_404_page_is_scrolled_into_view(
    #[values(Device::Desktop, Device::Phone)] device: Device,
    #[case] how: HowToOpen,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    match how {
        HowToOpen::Link => {
            page.locator("main ul")
                .get_by_role(AriaRole::Link, Some(named("work")))
                .click(None)
                .await?;
        }
        HowToOpen::Command => run_in_page_terminal(page, "cd work").await?,
        // The navigation of a phone has its links in a menu.
        HowToOpen::Navigation if device.is_phone() => {
            page.get_by_role(AriaRole::Button, Some(named("Open the menu")))
                .click(None)
                .await?;
            page.get_by_role(AriaRole::Dialog, Some(named("Main")))
                .get_by_role(AriaRole::Link, Some(named("Work")))
                .click(None)
                .await?;
        }
        HowToOpen::Navigation => {
            page.get_by_role(AriaRole::Navigation, Some(named("Main")))
                .get_by_role(AriaRole::Link, Some(named("Work")))
                .click(None)
                .await?;
        }
    }
    expect_page(page).to_have_url_regex("/#work$").await?;
    let top = section_top(page, "work").await?;
    assert!(
        (-100.0..200.0).contains(&top),
        "the Work section is {top} px from the top of the window"
    );
    session.close().await
}

/// A way to open a section of the home page from the "not found" page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HowToOpen {
    /// A link in the list of the terminal.
    Link,
    /// A command in the terminal.
    Command,
    /// A link in the navigation: in the pill on desktop, in the menu on a
    /// phone.
    Navigation,
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_404_terminal_runs_its_commands(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    let terminal = page_terminal(page);
    let log = page_terminal_log(page);

    run_in_page_terminal(page, "help").await?;
    expect(log.clone())
        .to_contain_text("<page>  cd <page>  ls  cat reason.txt  help  clear  exit")
        .await?;

    // The first lines have one list of links. `ls` prints a second one.
    run_in_page_terminal(page, "ls").await?;
    expect(terminal.locator("ul")).to_have_count(2).await?;
    expect(log.get_by_role(AriaRole::Link, Some(named("work"))))
        .to_have_attribute("href", "/#work")
        .await?;

    run_in_page_terminal(page, "cat reason.txt").await?;
    expect(log.clone())
        .to_contain_text("The link is old, or the address has a typo.")
        .await?;

    run_in_page_terminal(page, "cd nowhere").await?;
    expect(log.clone())
        .to_contain_text("cd: no such page: nowhere")
        .await?;

    run_in_page_terminal(page, "deploy").await?;
    expect(log.clone())
        .to_contain_text("Command not found: deploy.")
        .await?;

    // `clear` removes every line, also the lines that the page starts with.
    run_in_page_terminal(page, "clear").await?;
    expect(log).to_have_text("").await?;
    expect(terminal.locator("ul")).to_be_hidden().await?;
    expect(page_terminal_input(page)).to_be_visible().await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_404_terminal_closes_and_opens_again_from_its_first_lines(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    let terminal = page_terminal(page);
    let log = page_terminal_log(page);
    let open_button = page.get_by_role(AriaRole::Button, Some(named("Open terminal")));

    // The close button hides the window. The button that shows it again
    // appears and takes the focus.
    run_in_page_terminal(page, "help").await?;
    terminal
        .get_by_role(AriaRole::Button, Some(named("Close the terminal")))
        .click(None)
        .await?;
    expect(terminal.clone()).to_be_hidden().await?;
    expect(open_button.clone()).to_be_focused().await?;

    open_button.click(None).await?;
    expect(terminal.clone()).to_be_visible().await?;
    expect(open_button.clone()).to_be_hidden().await?;
    expect(page_terminal_input(page)).to_be_focused().await?;
    expect(log.clone()).to_have_text("").await?;
    expect(terminal.clone())
        .to_contain_text("cd /no-such-page")
        .await?;

    // `exit` hides it too. `clear` first, so the next open must bring the
    // first lines back.
    run_in_page_terminal(page, "clear").await?;
    run_in_page_terminal(page, "exit").await?;
    expect(terminal.clone()).to_be_hidden().await?;
    expect(open_button.clone()).to_be_visible().await?;

    // The quick menu opens this terminal, and not the terminal overlay.
    let keyboard = page.keyboard();
    open_quick_menu(page).await?;
    keyboard.type_text("terminal", None).await?;
    keyboard.press("Enter", None).await?;
    expect(terminal.clone()).to_be_visible().await?;
    expect(page.locator("dialog[open]"))
        .to_have_count(0)
        .await?;
    expect(terminal.locator("ul")).to_be_visible().await?;
    expect(open_button).to_be_hidden().await?;
    expect(page_terminal_input(page)).to_be_focused().await?;

    // The quick menu also starts an open terminal again.
    run_in_page_terminal(page, "help").await?;
    open_quick_menu(page).await?;
    keyboard.type_text("terminal", None).await?;
    keyboard.press("Enter", None).await?;
    expect(page.locator("dialog[open]"))
        .to_have_count(0)
        .await?;
    expect(log).to_have_text("").await?;
    expect(terminal).to_be_visible().await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_404_terminal_moves_and_resizes_and_the_page_stays_in_place(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    page_terminal_is_open(page).await?;
    let terminal = page_terminal(page);
    let start = page_terminal_box(page).await?;
    let headline = Rect::of(&page.locator("h1")).await?;

    // The title bar drags the window.
    let grip = title_bar_grip(&terminal).await?;
    drag(page, grip, (grip.0 - 300.0, grip.1 + 50.0)).await?;
    assert_eq!(
        page_terminal_box(page).await?,
        start.moved(-300.0, 50.0),
        "the window did not follow the pointer"
    );

    // The command line has the focus again, so the keys go to the terminal.
    let keyboard = page.keyboard();
    keyboard.type_text("cat reason.txt", None).await?;
    keyboard.press("Enter", None).await?;
    expect(page_terminal_log(page))
        .to_contain_text("The link is old")
        .await?;

    // The bottom-right corner moves the right and bottom edges. A press 2 px
    // inside the window is on the handle.
    let Rect {
        left,
        top,
        right,
        bottom,
    } = page_terminal_box(page).await?;
    drag(
        page,
        (right - 2.0, bottom - 2.0),
        (right + 98.0, bottom + 58.0),
    )
    .await?;
    assert_eq!(
        page_terminal_box(page).await?,
        Rect::new(left, top, right + 100.0, bottom + 60.0),
        "the bottom-right corner did not resize the window"
    );

    // The left edge moves alone, and the right edge stays.
    drag(page, (left + 2.0, top + 200.0), (left - 48.0, top + 300.0)).await?;
    assert_eq!(
        page_terminal_box(page).await?,
        Rect::new(left - 50.0, top, right + 100.0, bottom + 60.0),
        "the left edge did not resize the window"
    );

    // The window is not in the flow of the page, so the page did not move.
    assert_eq!(
        Rect::of(&page.locator("h1")).await?,
        headline,
        "the headline moved with the window"
    );

    // The next open puts the window back in its first place and size.
    terminal
        .get_by_role(AriaRole::Button, Some(named("Close the terminal")))
        .click(None)
        .await?;
    page.get_by_role(AriaRole::Button, Some(named("Open terminal")))
        .click(None)
        .await?;
    page_terminal_is_open(page).await?;
    assert_eq!(
        page_terminal_box(page).await?,
        start,
        "the window did not return to its first place"
    );
    session.close().await
}

/// How far, in pixels, the text box of a headline line may pass its column.
/// See `each_line_of_the_404_headline_fits_at_every_desktop_width`.
const HEADLINE_TOLERANCE: f64 = 2.0;

/// On desktop the headline shares the width of the window with the terminal.
/// Each line stays on one row (`white-space: nowrap`), so a line that is too
/// long would pass the edge of its column and lose its last letters.
///
/// "NO SUCH" fills its column on purpose (`pages.rs`). The box of the text
/// also holds the empty space at the right of the last letter, and the browser
/// rounds the width of each letter, so the box may pass the column by a pixel
/// or two while every letter still shows whole. 2 px allows for that, and is
/// far less than the width of any letter.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn each_line_of_the_404_headline_fits_at_every_desktop_width(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    let mut too_wide = Vec::new();
    for width in [1024, 1100, 1280, 1425, 1440, 1920] {
        page.set_viewport_size(Viewport { width, height: 900 })
            .await?;
        for path in ["/no-such-page", "/pt/nada", "/es/nada"] {
            session.open(path).await?;
            session.wait_for_fonts().await?;
            let headline = page.locator("h1");
            let column = Rect::of(&headline).await?;
            // The text of each line is in an inline box, as wide as the text.
            let lines = headline.locator(".line-inner > span").all().await?;
            assert_eq!(
                lines.len(),
                2,
                "{path} at {width} px: lines of the headline"
            );
            for (index, line) in lines.iter().enumerate() {
                let text = settled(line).await?;
                if !column.contains_horizontally(&text, HEADLINE_TOLERANCE) {
                    too_wide.push(format!(
                        "{path} at {width} px, line {index}: {:.1} px past the column",
                        (text.right - column.right).max(column.left - text.left)
                    ));
                }
            }
        }
    }
    assert!(
        too_wide.is_empty(),
        "headline lines wider than their column: {too_wide:#?}"
    );
    session.close().await
}

/// A phone has no button that shows the terminal again, so the terminal
/// cannot close there.
#[rstest]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_404_terminal_on_a_phone_does_not_close_or_take_the_focus(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/no-such-page").await?;
    let terminal = page_terminal(page);
    expect(terminal.clone()).to_be_visible().await?;
    // The focus would open the keyboard of the phone.
    expect(page_terminal_input(page))
        .not()
        .to_be_focused()
        .await?;
    expect(page.get_by_role(AriaRole::Link, Some(named("Go to the home page"))))
        .to_be_visible()
        .await?;
    expect(page.get_by_role(AriaRole::Button, Some(named("Open terminal"))))
        .to_be_hidden()
        .await?;
    expect(terminal.get_by_role(AriaRole::Button, Some(named("Close the terminal"))))
        .to_be_hidden()
        .await?;

    // `exit` starts the terminal again from its first lines.
    let log = page_terminal_log(page);
    run_in_page_terminal(page, "clear").await?;
    run_in_page_terminal(page, "help").await?;
    run_in_page_terminal(page, "exit").await?;
    expect(terminal.clone()).to_be_visible().await?;
    expect(log).to_have_text("").await?;
    expect(terminal.locator("ul")).to_be_visible().await?;
    session.close().await
}

/// How far the tap area of a page name on a phone reaches past its text: 4 px
/// to each side (`tap-area` in the CSS) and 6 px above and below (the page
/// names in `lost_request.rs` make it shorter on a phone).
const TAP_AREA_SIDE: f64 = 4.0;
const TAP_AREA_END: f64 = 6.0;

/// The tap areas of the page names in the terminal of the "not found" page,
/// on a phone. A tap area is an invisible `::after` box around the text of
/// its link.
///
/// Call it once the terminal stops moving (`page_terminal_is_open`). The boxes
/// are read one after the other, so a box read during the rise at page load
/// would be out of line with the next one.
async fn page_link_tap_areas(page: &Page) -> Result<Vec<Rect>> {
    let links = page.locator("section.page-window ul a").all().await?;
    for link in &links {
        // The insets that `TAP_AREA_SIDE` and `TAP_AREA_END` describe.
        for (edge, inset) in [
            ("top", "-6px"),
            ("bottom", "-6px"),
            ("left", "-4px"),
            ("right", "-4px"),
        ] {
            expect(link.clone())
                .to_have_css_pseudo(edge, inset, "after")
                .await?;
        }
    }
    // The boxes last, and close together in time.
    let mut areas = Vec::with_capacity(links.len());
    for link in &links {
        areas.push(Rect::of(link).await?.grown(TAP_AREA_SIDE, TAP_AREA_END));
    }
    Ok(areas)
}

#[rstest]
#[case::english("/no-such-page")]
#[case::portuguese("/pt/nada")]
#[case::spanish("/es/nada")]
#[tokio::test]
async fn the_404_terminal_on_a_phone_wraps_its_links_into_rows_that_do_not_overlap(
    #[case] path: &str,
) -> Result<()> {
    let session = Session::start(Device::Phone).await?;
    let page = session.page();
    session.open(path).await?;
    page_terminal_is_open(page).await?;
    let areas = page_link_tap_areas(page).await?;
    assert_eq!(areas.len(), 6, "the list has six page names");

    let window_right = page_terminal_box(page).await?.right;
    for (index, area) in areas.iter().enumerate() {
        assert!(
            area.right <= window_right,
            "link {index} passes the right edge of the terminal"
        );
        assert!(
            area.height() >= 24.0,
            "the tap area of link {index} is under 24 px tall"
        );
        if let Some(next) = areas.get(index + 1) {
            // A small tolerance: the browser rounds the boxes to parts of a
            // pixel.
            if next.top - area.top < 1.0 {
                assert!(
                    next.left >= area.right - 0.5,
                    "the tap areas of links {index} and {} overlap",
                    index + 1
                );
                assert!(
                    next.left - area.right < 24.0,
                    "links {index} and {} are far apart",
                    index + 1
                );
            } else {
                assert!(
                    next.top >= area.bottom - 0.5,
                    "the tap area of link {index} reaches into the next row"
                );
                assert!(
                    next.left < area.left + 1.0 || index == 0,
                    "a new row does not start at the left edge"
                );
            }
        }
    }
    assert!(
        areas[5].top > areas[0].top,
        "the names do not wrap onto a second row"
    );
    session.close().await
}
