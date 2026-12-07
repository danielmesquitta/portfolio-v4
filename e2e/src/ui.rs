//! Small steps that many tests share: find by name, check the headline, open
//! the quick menu, and drag with the mouse.

use playwright_rs::{AriaRole, GetByRoleOptions, Locator, Page, Result, expect};

use crate::rect::Rect;

/// Matches an element by its accessible name: a case-insensitive substring, as
/// in Playwright's `getByRole(role, { name })`.
pub fn named(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name)
}

/// Checks that the page headline contains these words, in any case.
///
/// CSS shows the headline in uppercase, and `playwright-rs` compares the text as
/// shown (`innerText`), while Playwright for TypeScript compares the source text
/// (`textContent`). The words go into a regex, so they must not contain regex
/// symbols.
///
/// # Errors
///
/// Fails when the headline does not contain the words within 5 seconds.
pub async fn expect_headline(page: &Page, words: &str) -> Result<()> {
    expect(page.locator("h1"))
        .to_contain_text_regex(&format!("(?i){words}"))
        .await
}

/// Opens the quick menu with the shortcut and waits until it shows.
///
/// The code of the overlays loads just after the page becomes interactive. A
/// key typed before the menu shows would go to the page, not to its search
/// field.
///
/// # Errors
///
/// Fails when the menu does not show within 5 seconds.
pub async fn open_quick_menu(page: &Page) -> Result<()> {
    page.keyboard().press("ControlOrMeta+k", None).await?;
    expect(page.get_by_role(AriaRole::Dialog, Some(named("Quick menu"))))
        .to_be_visible()
        .await
}

/// A point on the title bar of a terminal that is not on the close button:
/// the middle of the window name.
///
/// # Errors
///
/// Fails when the terminal shows no window name.
pub async fn title_bar_grip(terminal: &Locator) -> Result<(f64, f64)> {
    let name = Rect::of(&terminal.get_by_text("daniel@portfolio", true)).await?;
    Ok((
        name.left + name.width() / 2.0,
        name.top + name.height() / 2.0,
    ))
}

/// Presses the mouse at `from`, moves it to `to`, and releases it.
///
/// # Errors
///
/// Fails when the browser does not take the mouse events.
pub async fn drag(page: &Page, from: (f64, f64), to: (f64, f64)) -> Result<()> {
    let mouse = page.mouse();
    mouse.move_to(from.0, from.1, None).await?;
    mouse.down(None).await?;
    mouse.move_to(to.0, to.1, None).await?;
    mouse.up(None).await
}

/// The size of the window of the page in CSS pixels: width and height.
///
/// # Panics
///
/// Panics when the page has no fixed viewport. Every [`crate::Session`] sets one.
pub fn window_size(page: &Page) -> (f64, f64) {
    let viewport = page.viewport_size().expect("every session sets a viewport");
    (f64::from(viewport.width), f64::from(viewport.height))
}
