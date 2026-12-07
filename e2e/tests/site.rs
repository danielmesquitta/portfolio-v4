//! Browser tests for the whole site.
//!
//! Run them with `make e2e`, which builds the site and serves it with
//! `wrangler dev` first: the exported pages and the Ask AI Worker, as on
//! Cloudflare.
//! Most tests run once per [`Device`]. A test that only makes sense on one
//! device has only that case.

use std::time::Duration;

use e2e::{Device, Javascript, Motion, Session, Settings, openai};
use playwright_rs::{
    AriaRole, GetByRoleOptions, Locator, Page, Result, Viewport, expect, expect_page,
};
use rstest::rstest;

/// Matches an element by its accessible name: a case-insensitive substring, as
/// in Playwright's `getByRole(role, { name })`.
fn named(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name)
}

/// Checks that the page headline contains these words, in any case.
///
/// CSS shows the headline in uppercase, and `playwright-rs` compares the text as
/// shown (`innerText`), while Playwright for TypeScript compares the source text
/// (`textContent`). The words go into a regex, so they must not contain regex
/// symbols.
async fn expect_headline(page: &Page, words: &str) -> Result<()> {
    expect(page.locator("h1"))
        .to_contain_text_regex(&format!("(?i){words}"))
        .await
}

// ---------------------------------------------------------------------------
// Languages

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
    let footer = page.locator("footer");
    let year: u32 = footer
        .evaluate("() => new Date().getUTCFullYear()", None::<()>)
        .await?;
    expect(footer)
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

/// Writes the language cookie of `leptos_i18n`, as a visitor has it after a
/// click on the language switch.
async fn set_language_cookie(page: &Page, language: &str) -> Result<()> {
    // The script returns a value because the crate cannot read `undefined`.
    let _: bool = page
        .evaluate(
            "language => { document.cookie = `i18n_pref_locale=${language}; path=/`; return true; }",
            Some(&language),
        )
        .await?;
    Ok(())
}

/// The cookie holds the language a visitor picked, so it wins over the
/// language of the browser.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_language_cookie_wins_over_the_browser_language(#[case] device: Device) -> Result<()> {
    let session = Session::start_with(device, Settings::default().locale("pt-BR")).await?;
    let page = session.page();
    // A page that never redirects, to set the cookie on.
    session.open("/en").await?;

    set_language_cookie(page, "es").await?;
    session.open("/").await?;
    expect_page(page).to_have_url_regex("/es$").await?;
    expect(page.locator("html"))
        .to_have_attribute("lang", "es")
        .await?;

    set_language_cookie(page, "en").await?;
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

// ---------------------------------------------------------------------------
// Not found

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

/// The box of the terminal of the "not found" page in pixels: left, top,
/// right, bottom.
async fn page_terminal_box(page: &Page) -> Result<[f64; 4]> {
    page.evaluate(
        "() => {
            const box = document.querySelector('section.page-window').getBoundingClientRect();
            return [box.left, box.top, box.right, box.bottom];
        }",
        None::<&()>,
    )
    .await
}

/// Waits until the open animation of the terminal of the "not found" page has
/// ended, so that the window has its final size. It also waits for the
/// animation of the box around the window: on page load that box rises 12 px
/// into place, and the window moves with it.
async fn page_terminal_is_open(page: &Page) -> Result<()> {
    expect(page_terminal(page)).to_be_visible().await?;
    expect(page_terminal(page))
        .to_have_css("scale", "none")
        .await?;
    // Only the animations of the box itself. With `subtree`, an animation
    // that never ends inside the window would make this wait forever.
    page.evaluate::<(), ()>(
        "() => Promise.all(
            document.querySelector('section.page-window').parentElement
                .getAnimations()
                .map((animation) => animation.finished),
        ).then(() => {})",
        None,
    )
    .await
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

/// While the browser loads the page that a command opens, the terminal must
/// look as the visitor left it: the command in the command line, and no new
/// line. An empty command line would show its hint (`cd work`) for a moment.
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
    // The page saves how the terminal looks at the moment that the browser
    // leaves it. The storage of the session lasts into the next page.
    page.evaluate::<(), ()>(
        "() => addEventListener('pagehide', () => {
            const terminal = document.querySelector('section.page-window');
            sessionStorage.setItem('command-line', terminal.querySelector('input').value);
            sessionStorage.setItem('log', terminal.querySelector('[role=log]').textContent);
        })",
        None,
    )
    .await?;
    run_in_page_terminal(page, "cd about").await?;
    expect_page(page).to_have_url_regex("/#about$").await?;
    let left: [Option<String>; 2] = page
        .evaluate(
            "() => [sessionStorage.getItem('command-line'), sessionStorage.getItem('log')]",
            None::<&()>,
        )
        .await?;
    assert_eq!(
        left,
        [Some("cd about".to_owned()), Some(String::new())],
        "the command line or the log changed before the page loaded"
    );
    session.close().await
}

/// Where the top of the section with this id is in the window, in pixels,
/// once the page has stopped scrolling. Waits up to 5 seconds for the section
/// to come near the top: the page loads, and then it scrolls. "Near" allows
/// for the text above the section, which can change its height a little when
/// the fonts arrive.
async fn section_top(page: &Page, id: &str) -> Result<f64> {
    page.evaluate(
        &format!(
            "async () => {{
                const top = () => document.getElementById('{id}')?.getBoundingClientRect().top ?? 1e9;
                let last = top();
                for (let i = 0; i < 50; i++) {{
                    await new Promise((done) => setTimeout(done, 100));
                    const now = top();
                    if (now === last && now > -100 && now < 200) break;
                    last = now;
                }}
                return last;
            }}"
        ),
        None::<&()>,
    )
    .await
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
    let [left, top, right, bottom] = start;
    let headline = page
        .locator("h1")
        .bounding_box()
        .await?
        .expect("the headline is on the page");

    // The title bar drags the window.
    let grip = title_bar_grip(&terminal).await?;
    drag(page, grip, (grip.0 - 300.0, grip.1 + 50.0)).await?;
    assert_eq!(
        page_terminal_box(page).await?,
        [left - 300.0, top + 50.0, right - 300.0, bottom + 50.0],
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
    let [left, top, right, bottom] = page_terminal_box(page).await?;
    drag(
        page,
        (right - 2.0, bottom - 2.0),
        (right + 98.0, bottom + 58.0),
    )
    .await?;
    assert_eq!(
        page_terminal_box(page).await?,
        [left, top, right + 100.0, bottom + 60.0],
        "the bottom-right corner did not resize the window"
    );

    // The left edge moves alone, and the right edge stays.
    drag(page, (left + 2.0, top + 200.0), (left - 48.0, top + 300.0)).await?;
    assert_eq!(
        page_terminal_box(page).await?,
        [left - 50.0, top, right + 100.0, bottom + 60.0],
        "the left edge did not resize the window"
    );

    // The window is not in the flow of the page, so the page did not move.
    let headline_now = page
        .locator("h1")
        .bounding_box()
        .await?
        .expect("the headline is on the page");
    assert_eq!(
        (headline_now.x, headline_now.y, headline_now.width),
        (headline.x, headline.y, headline.width),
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

/// On desktop the headline shares the width of the window with the terminal.
/// A headline line that breaks in two makes the page one line taller.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn each_line_of_the_404_headline_fits_at_every_desktop_width(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    for width in [1024, 1100, 1280, 1425, 1440, 1920] {
        page.set_viewport_size(Viewport { width, height: 900 })
            .await?;
        for path in ["/no-such-page", "/pt/nada", "/es/nada"] {
            session.open(path).await?;
            // How many times taller each line is than one line of text.
            let lines: Vec<f64> = page
                .evaluate(
                    "async () => {
                        await document.fonts.ready;
                        const height = parseFloat(getComputedStyle(document.querySelector('h1')).lineHeight);
                        return [...document.querySelectorAll('h1 .line-inner')]
                            .map((line) => Math.round(line.getBoundingClientRect().height / height));
                    }",
                    None::<&()>,
                )
                .await?;
            assert_eq!(lines, [1.0, 1.0], "{path} at {width} px");
        }
    }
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

/// The tap areas of the page names in the terminal of the "not found" page,
/// in pixels: left, top, right, bottom. A tap area is larger than the text of
/// its link (`tap-area` in the CSS).
async fn page_link_tap_areas(page: &Page) -> Result<Vec<[f64; 4]>> {
    page.evaluate(
        "() => [...document.querySelectorAll('section.page-window ul a')].map((link) => {
            const box = link.getBoundingClientRect();
            const area = getComputedStyle(link, '::after');
            return [
                box.left + parseFloat(area.left),
                box.top + parseFloat(area.top),
                box.right - parseFloat(area.right),
                box.bottom - parseFloat(area.bottom),
            ];
        })",
        None::<&()>,
    )
    .await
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
    expect(page_terminal(page)).to_be_visible().await?;
    let areas = page_link_tap_areas(page).await?;
    assert_eq!(areas.len(), 6, "the list has six page names");

    let [.., window_right, _] = page_terminal_box(page).await?;
    for (index, [left, top, right, bottom]) in areas.iter().enumerate() {
        assert!(
            *right <= window_right,
            "link {index} passes the right edge of the terminal"
        );
        assert!(
            bottom - top >= 24.0,
            "the tap area of link {index} is under 24 px tall"
        );
        if let Some([next_left, next_top, ..]) = areas.get(index + 1) {
            // A small tolerance: the browser rounds the boxes to parts of a
            // pixel.
            if next_top - top < 1.0 {
                assert!(
                    *next_left >= right - 0.5,
                    "the tap areas of links {index} and {} overlap",
                    index + 1
                );
                assert!(
                    next_left - right < 24.0,
                    "links {index} and {} are far apart",
                    index + 1
                );
            } else {
                assert!(
                    *next_top >= bottom - 0.5,
                    "the tap area of link {index} reaches into the next row"
                );
                assert!(
                    *next_left < *left + 1.0 || index == 0,
                    "a new row does not start at the left edge"
                );
            }
        }
    }
    let first_top = areas[0][1];
    let last_top = areas[5][1];
    assert!(
        last_top > first_top,
        "the names do not wrap onto a second row"
    );
    session.close().await
}

// ---------------------------------------------------------------------------
// Layout and motion

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_numbers_count_up_to_their_final_value(#[case] device: Device) -> Result<()> {
    let settings = Settings::default().motion(Motion::NoPreference);
    let session = Session::start_with(device, settings).await?;
    let page = session.page();
    session.open("/").await?;
    let stats = page.locator("section[aria-labelledby=belief-heading] ul");
    stats.scroll_into_view_if_needed().await?;
    expect(stats.clone())
        .with_timeout(Duration::from_secs(5))
        .to_contain_text("≈$5M")
        .await?;
    expect(stats.clone()).to_contain_text("20%").await?;
    expect(stats).to_contain_text("130M+").await?;
    session.close().await
}

/// A translated number can be much wider than the English one. Each number must
/// stay on one row and inside its column, at the widest and the narrowest
/// four-column layout and on a phone.
#[rstest]
#[case::desktop(Device::Desktop, &[1440, 1280, 1024])]
#[case::phone(Device::Phone, &[390, 320])]
#[tokio::test]
async fn each_number_stays_on_one_row(
    #[case] device: Device,
    #[case] widths: &[u32],
) -> Result<()> {
    // Reduced motion shows the final values at once, so the check does not
    // measure a number in the middle of its count.
    let settings = Settings::default().motion(Motion::Reduce);
    let session = Session::start_with(device, settings).await?;
    let page = session.page();
    // The site remembers the last language, so "/" is English only while it
    // is the first page of the session. So each language opens once, and the
    // window changes width under it.
    for path in ["/", "/pt", "/es"] {
        session.open(path).await?;
        for &width in widths {
            page.set_viewport_size(Viewport { width, height: 900 })
                .await?;
            let broken: Vec<String> = page
                .evaluate(
                    "async () => {
                        await document.fonts.ready;
                        const numbers = document.querySelectorAll(
                            'section[aria-labelledby=belief-heading] ul > li > p:first-child',
                        );
                        if (numbers.length !== 4) return [`found ${numbers.length} numbers`];
                        return [...numbers].flatMap((number) => {
                            const text = number.textContent.trim();
                            const style = getComputedStyle(number);
                            const rows = Math.round(
                                number.getBoundingClientRect().height / parseFloat(style.lineHeight),
                            );
                            const overflow = number.scrollWidth - number.clientWidth;
                            const problems = [];
                            if (rows !== 1) problems.push(`${rows} rows`);
                            if (overflow > 0) problems.push(`${overflow}px too wide`);
                            return problems.length ? [`${text}: ${problems.join(', ')}`] : [];
                        });
                    }",
                    None::<&()>,
                )
                .await?;
            assert!(
                broken.is_empty(),
                "numbers that do not fit on {path} at {width}px: {broken:?}"
            );
        }
    }
    session.close().await
}

/// The first principle of "How I think": far below the first window on both
/// devices, so it waits for the reader.
const PRINCIPLE: &str = "section[aria-labelledby=principles-heading] li";

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn a_block_below_the_window_enters_when_it_scrolls_into_view(
    #[case] device: Device,
) -> Result<()> {
    let settings = Settings::default().motion(Motion::NoPreference);
    let session = Session::start_with(device, settings).await?;
    let page = session.page();
    session.open("/").await?;
    let principle = page.locator(PRINCIPLE).first();
    let title = principle.locator("h3");
    expect(principle.clone())
        .to_have_attribute("data-reveal", "out")
        .await?;
    expect(title.clone()).to_have_css("opacity", "0").await?;
    principle.scroll_into_view_if_needed().await?;
    expect(principle)
        .to_have_attribute("data-reveal", "in")
        .await?;
    expect(title).to_have_css("opacity", "1").await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn reduced_motion_hides_no_block_and_shows_no_progress_line(
    #[case] device: Device,
) -> Result<()> {
    let settings = Settings::default().motion(Motion::Reduce);
    let session = Session::start_with(device, settings).await?;
    let page = session.page();
    session.open("/").await?;
    // The block is still below the window, and it is not hidden.
    expect(page.locator(PRINCIPLE).first().locator("h3"))
        .to_have_css("opacity", "1")
        .await?;
    expect(page.locator(".scroll-progress"))
        .to_be_hidden()
        .await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_hero_chart_grows_at_page_load(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    page.goto("/", None).await?;
    // The Go bar is the second bar. A finished animation stays in the list,
    // so the check does not depend on how fast the page loads.
    let grows: bool = page
        .evaluate(
            "() => document.querySelectorAll('.bar-grow')[1]
                .getAnimations().some((animation) => animation.animationName === 'bar-grow')",
            None::<&()>,
        )
        .await?;
    assert!(grows, "the Go bar has no grow animation");
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_page_never_scrolls_sideways(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    for path in ["/", "/pt", "/es"] {
        session.open(path).await?;
        let overflow: i64 = page
            .evaluate(
                "() => document.documentElement.scrollWidth - document.documentElement.clientWidth",
                None::<&()>,
            )
            .await?;
        assert!(overflow <= 0, "{overflow}px of sideways overflow on {path}");
    }
    session.close().await
}

/// On desktop, each work card has a fixed 640 px height with `overflow-hidden`.
/// Verify that no card clips its text or tag list at standard or narrow desktop widths.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn work_cards_never_clip_vertically_on_desktop(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    for width in [1440, 1024] {
        page.set_viewport_size(Viewport { width, height: 900 })
            .await?;
        for path in ["/", "/pt", "/es"] {
            session.open(path).await?;
            let clipped: Vec<String> = page
                .evaluate(
                    "() => [...document.querySelectorAll('.deck > li > div')]
                        .flatMap((card) => {
                            const article = card.querySelector('article');
                            if (!article) return [];
                            const cardBox = card.getBoundingClientRect();
                            const last = article.lastElementChild;
                            const lastBottom = last ? last.getBoundingClientRect().bottom : 0;
                            const overflow = Math.max(
                                article.scrollHeight - card.clientHeight,
                                Math.round(lastBottom - cardBox.bottom),
                            );
                            if (overflow > 1) {
                                const title = article.querySelector('h3')?.textContent ?? '?';
                                return [`${title}: +${overflow}px`];
                            }
                            return [];
                        })",
                    None::<&()>,
                )
                .await?;
            assert!(
                clipped.is_empty(),
                "work card overflow on {path} at {width}px: {clipped:?}"
            );
        }
    }
    session.close().await
}

// ---------------------------------------------------------------------------
// Quick menu and terminal (desktop only: the phone has no shortcut or search
// button)

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_quick_menu_opens_with_the_shortcut_filters_and_closes_with_escape(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let keyboard = page.keyboard();
    keyboard.press("ControlOrMeta+k", None).await?;
    let menu = page.get_by_role(AriaRole::Dialog, Some(named("Quick menu")));
    expect(menu.clone()).to_be_visible().await?;

    keyboard.type_text("email", None).await?;
    let options = menu.get_by_role(AriaRole::Option, None);
    expect(options.clone()).to_have_count(1).await?;
    expect(options).to_have_text("Copy email address").await?;

    page.get_by_role(AriaRole::Combobox, None)
        .fill("kubernetes", None)
        .await?;
    expect(menu.clone())
        .to_contain_text("No result for \"kubernetes\".")
        .await?;

    keyboard.press("Escape", None).await?;
    expect(menu).to_be_hidden().await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn enter_in_the_quick_menu_goes_to_a_section(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    // The button in the navigation. Writing has a "Search on LinkedIn" button too.
    page.locator("header")
        .get_by_role(AriaRole::Button, Some(named("Search")))
        .click(None)
        .await?;
    // See `open_quick_menu`: the menu must show before a key is typed.
    expect(page.get_by_role(AriaRole::Dialog, Some(named("Quick menu"))))
        .to_be_visible()
        .await?;
    let keyboard = page.keyboard();
    keyboard.type_text("writing", None).await?;
    keyboard.press("Enter", None).await?;
    expect_page(page).to_have_url_regex("#writing$").await?;
    expect(page.get_by_role(AriaRole::Dialog, Some(named("Quick menu"))))
        .to_be_hidden()
        .await?;
    session.close().await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_quick_menu_opens_the_terminal_which_runs_commands(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let keyboard = page.keyboard();
    open_quick_menu(page).await?;
    keyboard.type_text("terminal", None).await?;
    keyboard.press("Enter", None).await?;
    let terminal = page.get_by_role(AriaRole::Dialog, Some(named("Terminal")));
    expect(terminal.clone()).to_be_visible().await?;

    let input = terminal.get_by_role(AriaRole::Textbox, Some(named("Command")));
    let log = terminal.get_by_role(AriaRole::Log, None);
    input.fill("whoami", None).await?;
    input.press("Enter", None).await?;
    expect(log.clone())
        .to_contain_text("Software Engineer at Reddit.")
        .await?;

    input.fill("deploy", None).await?;
    input.press("Enter", None).await?;
    expect(log)
        .to_contain_text("Command not found: deploy.")
        .await?;

    input.fill("exit", None).await?;
    input.press("Enter", None).await?;
    expect(terminal).to_be_hidden().await?;
    session.close().await
}

/// Opens the quick menu with the shortcut and waits until it shows.
///
/// The code of the overlays loads just after the page becomes interactive. A
/// key typed before the menu shows would go to the page, not to its search
/// field.
async fn open_quick_menu(page: &Page) -> Result<()> {
    page.keyboard().press("ControlOrMeta+k", None).await?;
    expect(page.get_by_role(AriaRole::Dialog, Some(named("Quick menu"))))
        .to_be_visible()
        .await
}

/// Opens the terminal from the quick menu.
async fn open_terminal(page: &Page) -> Result<Locator> {
    let keyboard = page.keyboard();
    open_quick_menu(page).await?;
    keyboard.type_text("terminal", None).await?;
    keyboard.press("Enter", None).await?;
    let terminal = page.get_by_role(AriaRole::Dialog, Some(named("Terminal")));
    // The open animation scales the window. Wait for its end, so that the
    // window has its final size.
    expect(terminal.clone())
        .to_have_css("scale", "none")
        .await?;
    Ok(terminal)
}

/// A point on the title bar of the terminal that is not on the close button:
/// the middle of the window name.
async fn title_bar_grip(terminal: &Locator) -> Result<(f64, f64)> {
    let name = terminal
        .get_by_text("daniel@portfolio", true)
        .bounding_box()
        .await?
        .expect("the window name is on the page");
    Ok((name.x + name.width / 2.0, name.y + name.height / 2.0))
}

/// Presses the mouse at `from`, moves it to `to`, and releases it.
async fn drag(page: &Page, from: (f64, f64), to: (f64, f64)) -> Result<()> {
    let mouse = page.mouse();
    mouse.move_to(from.0, from.1, None).await?;
    mouse.down(None).await?;
    mouse.move_to(to.0, to.1, None).await?;
    mouse.up(None).await
}

/// The free space between the terminal and the viewport, in whole pixels:
/// left, top, right, bottom.
async fn terminal_gaps(page: &Page) -> Result<Vec<i64>> {
    page.evaluate(
        "() => {
            const box = document.querySelector('dialog[open]').getBoundingClientRect();
            const root = document.documentElement;
            return [box.left, box.top, root.clientWidth - box.right, root.clientHeight - box.bottom]
                .map(Math.round);
        }",
        None::<&()>,
    )
    .await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_title_bar_drags_the_terminal_inside_the_viewport(
    #[case] device: Device,
) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let terminal = open_terminal(page).await?;
    let centered = terminal_gaps(page).await?;

    let grip = title_bar_grip(&terminal).await?;
    drag(page, grip, (grip.0 + 200.0, grip.1 + 100.0)).await?;
    assert_eq!(
        terminal_gaps(page).await?,
        [
            centered[0] + 200,
            centered[1] + 100,
            centered[2] - 200,
            centered[3] - 100
        ],
        "the window did not follow the pointer"
    );

    // The command input has the focus again, so the keys go to the terminal.
    let keyboard = page.keyboard();
    keyboard.type_text("whoami", None).await?;
    keyboard.press("Enter", None).await?;
    expect(terminal.get_by_role(AriaRole::Log, None))
        .to_contain_text("Software Engineer at Reddit.")
        .await?;

    // A drag past a corner stops at the edges of the viewport.
    drag(page, title_bar_grip(&terminal).await?, (1439.0, 899.0)).await?;
    let gaps = terminal_gaps(page).await?;
    assert_eq!(
        gaps[2..],
        [0, 0],
        "the window is not at the right and bottom edges"
    );
    drag(page, title_bar_grip(&terminal).await?, (0.0, 0.0)).await?;
    let gaps = terminal_gaps(page).await?;
    assert_eq!(
        gaps[..2],
        [0, 0],
        "the window is not at the left and top edges"
    );

    // The next open starts in the center.
    keyboard.press("Escape", None).await?;
    expect(terminal.clone()).to_be_hidden().await?;
    open_terminal(page).await?;
    assert_eq!(
        terminal_gaps(page).await?,
        centered,
        "the window did not return to the center"
    );
    session.close().await
}

/// The box of the terminal in pixels: left, top, right, bottom. The numbers
/// are not rounded, so a test sees a window that is between two pixels.
async fn terminal_box(page: &Page) -> Result<[f64; 4]> {
    page.evaluate(
        "() => {
            const box = document.querySelector('dialog[open]').getBoundingClientRect();
            return [box.left, box.top, box.right, box.bottom];
        }",
        None::<&()>,
    )
    .await
}

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_edges_resize_the_terminal_inside_the_viewport(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let terminal = open_terminal(page).await?;
    let start = terminal_box(page).await?;
    let [left, top, right, bottom] = start;
    assert_eq!(
        (right - left, bottom - top),
        (800.0, 520.0),
        "the default size"
    );

    // The bottom-right corner moves the right and bottom edges. A press 2 px
    // inside the window is on the handle.
    //
    // The new size is odd on both axes, so the center of the window is on half
    // a pixel. The edges must still be on whole pixels, and the window must
    // have no transform: a transform would draw them between two pixels, and
    // the edges that should stay would jump by a pixel during the resize.
    drag(
        page,
        (right - 2.0, bottom - 2.0),
        (right + 99.0, bottom + 59.0),
    )
    .await?;
    assert_eq!(
        terminal_box(page).await?,
        [left, top, right + 101.0, bottom + 61.0],
        "the corner did not move only the right and bottom edges"
    );
    expect(terminal.clone())
        .to_have_css("transform", "none")
        .await?;

    // The left edge moves alone, and only sideways.
    drag(page, (left + 2.0, top + 290.0), (left - 47.0, top + 400.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        [left - 49.0, top, right + 101.0, bottom + 61.0],
        "the left edge did not move alone"
    );

    // The command input has the focus again, so the keys go to the terminal.
    let keyboard = page.keyboard();
    keyboard.type_text("whoami", None).await?;
    keyboard.press("Enter", None).await?;
    expect(terminal.get_by_role(AriaRole::Log, None))
        .to_contain_text("Software Engineer at Reddit.")
        .await?;

    // A resize past a corner stops at the edges of the viewport.
    drag(page, (right + 99.0, bottom + 59.0), (1439.0, 899.0)).await?;
    assert_eq!(
        terminal_gaps(page).await?[2..],
        [0, 0],
        "the window is not at the right and bottom edges"
    );

    // The window does not get smaller than 360×240.
    let [left, top, right, bottom] = terminal_box(page).await?;
    drag(page, (left + 2.0, top + 2.0), (1439.0, 899.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        [right - 360.0, bottom - 240.0, right, bottom],
        "the window is not 360×240 with the same right and bottom edges"
    );

    // The title bar still drags the smaller window.
    let grip = title_bar_grip(&terminal).await?;
    drag(page, grip, (grip.0 - 100.0, grip.1 - 100.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        [right - 460.0, bottom - 340.0, right - 100.0, bottom - 100.0],
        "the drag did not move the resized window"
    );

    // The next open starts at the default size in the center.
    keyboard.press("Escape", None).await?;
    expect(terminal.clone()).to_be_hidden().await?;
    open_terminal(page).await?;
    assert_eq!(
        terminal_box(page).await?,
        start,
        "the window did not return to the default box"
    );
    session.close().await
}

// ---------------------------------------------------------------------------
// Ask AI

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

    // "instant", because the page scrolls smoothly when motion is allowed.
    let at_the_end: bool = page
        .evaluate(
            "() => {
                const height = document.documentElement.scrollHeight;
                window.scrollTo({ top: height, behavior: 'instant' });
                return window.scrollY + window.innerHeight >= height - 1;
            }",
            None::<&()>,
        )
        .await?;
    assert!(at_the_end, "the page did not scroll to its end");
    let in_window: bool = button
        .evaluate(
            "(el) => {
                const box = el.getBoundingClientRect();
                return box.top >= 0 && box.left >= 0
                    && box.bottom <= window.innerHeight && box.right <= window.innerWidth;
            }",
            None::<()>,
        )
        .await?;
    assert!(
        in_window,
        "the button left the window at the end of the page"
    );
    let covered: Vec<String> = button
        .evaluate(
            "(el) => {
                const button = el.getBoundingClientRect();
                return [...document.querySelectorAll('footer a, footer p')]
                    .filter((part) => {
                        const box = part.getBoundingClientRect();
                        return box.left < button.right && box.right > button.left
                            && box.top < button.bottom && box.bottom > button.top;
                    })
                    .map((part) => part.textContent);
            }",
            None::<()>,
        )
        .await?;
    assert!(covered.is_empty(), "the button covers {covered:?}");

    button.click(None).await?;
    let panel = page.get_by_role(AriaRole::Dialog, Some(named("Ask about my work")));
    expect(panel.clone()).to_be_visible().await?;
    // Desktop: a 520 px panel at the right. Phone: the full width.
    let width = if device.is_phone() { "390px" } else { "520px" };
    expect(panel.clone()).to_have_css("width", width).await?;
    page.keyboard().press("Escape", None).await?;
    expect(panel).to_be_hidden().await?;
    expect(button).to_be_visible().await?;
    session.close().await
}

// ---------------------------------------------------------------------------
// Navigation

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
    let overflow: String = page
        .evaluate(
            "() => getComputedStyle(document.querySelector('#writing ul')).overflowY",
            None::<&()>,
        )
        .await?;
    assert!(
        matches!(overflow.as_str(), "hidden" | "clip"),
        "the post track has overflow-y: {overflow}"
    );
    session.close().await
}

/// The search bar under the cards opens LinkedIn's search, with a filter that
/// keeps only Daniel's posts.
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

    // Record what the page opens, so the test loads nothing from LinkedIn.
    // The script returns a value because the crate cannot read `undefined`.
    let _: bool = page
        .evaluate(
            "() => {
                window.opened = [];
                window.open = (...args) => { window.opened.push(args); return null; };
                return true;
            }",
            None::<&()>,
        )
        .await?;
    field.fill("rate limiting", None).await?;
    expect(button.clone()).to_be_enabled().await?;
    button.click(None).await?;
    field.press("Enter", None).await?;
    let opened: Vec<Vec<String>> = page.evaluate("() => window.opened", None::<&()>).await?;
    let address = format!(
        "{SEARCH}?keywords=rate%20limiting&origin=FACETED_SEARCH\
         &fromMember=%5B%22ACoAAC8LPFIBVgunf77t7edV6htZvpGL11bjvE8%22%5D"
    );
    let call = [address.as_str(), "_blank", "noopener,noreferrer"];
    assert_eq!(opened, [call, call], "the button and the Enter key");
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
    page.locator("#education")
        // The script returns a value because the crate cannot read `undefined`.
        .evaluate::<bool, ()>(
            "(el) => { el.scrollIntoView({ block: 'center' }); return true; }",
            None,
        )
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

/// Scrolls the window at once: the page scrolls smoothly when motion is allowed.
async fn scroll_to(page: &Page, y: u32) -> Result<()> {
    // The script returns a value because the crate cannot read `undefined`.
    let _: bool = page
        .evaluate(
            &format!(
                "() => {{ window.scrollTo({{ top: {y}, behavior: 'instant' }}); return true; }}"
            ),
            None::<&()>,
        )
        .await?;
    Ok(())
}

/// Whether the navigation pill is inside the window, once its slide has ended.
async fn pill_in_window(page: &Page) -> Result<bool> {
    // The slide takes 300 ms.
    tokio::time::sleep(Duration::from_millis(500)).await;
    page.evaluate(
        "() => document.querySelector('header nav').getBoundingClientRect().top
            < window.innerHeight",
        None::<&()>,
    )
    .await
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

    scroll_to(page, 1200).await?;
    expect(hidden_bar.clone()).to_have_count(1).await?;
    assert!(
        !pill_in_window(page).await?,
        "the pill stayed after a scroll down"
    );

    scroll_to(page, 1100).await?;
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

// ---------------------------------------------------------------------------
// Files

/// The `Cache-Control` header that the site sends for `address`.
async fn cache_control(page: &Page, address: &str) -> Result<String> {
    page.evaluate(
        "async address => (await fetch(address)).headers.get('cache-control') ?? ''",
        Some(&address),
    )
    .await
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

    let stylesheet: String = page
        .evaluate(
            "() => new URL(document.querySelector('link#leptos').href).pathname",
            None::<&()>,
        )
        .await?;
    let policy = cache_control(page, &stylesheet).await?;
    // A release build puts a hash into the name: `portfolio-v4.<hash>.css`.
    if stylesheet.matches('.').count() > 1 {
        assert!(policy.contains("immutable"), "{stylesheet}: {policy}");
    } else {
        assert_eq!(policy, "no-cache", "{stylesheet}");
    }

    let font = cache_control(page, "/fonts/barlow-latin-400-normal.woff2").await?;
    assert!(font.contains("max-age=86400"), "a font: {font}");
    let icon = cache_control(page, "/favicon.ico").await?;
    assert!(icon.contains("max-age=86400"), "an icon: {icon}");

    for address in ["/", "/pt"] {
        let policy = cache_control(page, address).await?;
        assert!(
            !policy.contains("immutable") && !policy.contains("max-age=86400"),
            "the page {address}: {policy}"
        );
    }
    session.close().await
}

/// Only `/api/ask` runs code. Another address under `/api` is no file, and
/// the endpoint takes no `GET`.
#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_ask_endpoint_refuses_what_the_panel_never_sends(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let status = |method: &'static str, address: &'static str, body: Option<&'static str>| async move {
        page.evaluate::<_, u16>(
            "async ([method, address, body]) => (await fetch(address, { method, body })).status",
            Some(&(method, address, body)),
        )
        .await
    };
    assert_eq!(status("GET", "/api/ask", None).await?, 405);
    assert_eq!(status("POST", "/api/other", None).await?, 404);
    assert_eq!(status("POST", "/api/ask", Some("not JSON")).await?, 400);
    // A conversation with no question.
    let empty = r#"{"turns":[],"locale":"en"}"#;
    assert_eq!(status("POST", "/api/ask", Some(empty)).await?, 400);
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

// ---------------------------------------------------------------------------
// Without JavaScript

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
