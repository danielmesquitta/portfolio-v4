//! The quick menu and the terminal overlay (desktop only: the phone has no
//! shortcut or search button).

use e2e::rect::Rect;
use e2e::ui::{drag, named, open_quick_menu, title_bar_grip, window_size};
use e2e::{Device, Session};
use playwright_rs::{AriaRole, Locator, Page, Result, expect, expect_page};
use rstest::rstest;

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

/// The box of the open terminal. The numbers are not rounded, so a test sees
/// a window that is between two pixels.
async fn terminal_box(page: &Page) -> Result<Rect> {
    Rect::of(&page.locator("dialog[open]")).await
}

/// The free space between the terminal and the edges of the window, in whole
/// pixels: left, top, right, bottom.
async fn terminal_gaps(page: &Page) -> Result<[f64; 4]> {
    let terminal = terminal_box(page).await?;
    let (width, height) = window_size(page);
    Ok([
        terminal.left,
        terminal.top,
        width - terminal.right,
        height - terminal.bottom,
    ]
    .map(f64::round))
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
            centered[0] + 200.0,
            centered[1] + 100.0,
            centered[2] - 200.0,
            centered[3] - 100.0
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
        [0.0, 0.0],
        "the window is not at the right and bottom edges"
    );
    drag(page, title_bar_grip(&terminal).await?, (0.0, 0.0)).await?;
    let gaps = terminal_gaps(page).await?;
    assert_eq!(
        gaps[..2],
        [0.0, 0.0],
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

#[rstest]
#[case::desktop(Device::Desktop)]
#[tokio::test]
async fn the_edges_resize_the_terminal_inside_the_viewport(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    session.open("/").await?;
    let terminal = open_terminal(page).await?;
    let start = terminal_box(page).await?;
    let Rect {
        left,
        top,
        right,
        bottom,
    } = start;
    assert_eq!(
        (start.width(), start.height()),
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
        Rect::new(left, top, right + 101.0, bottom + 61.0),
        "the corner did not move only the right and bottom edges"
    );
    expect(terminal.clone())
        .to_have_css("transform", "none")
        .await?;

    // The left edge moves alone, and only sideways.
    drag(page, (left + 2.0, top + 290.0), (left - 47.0, top + 400.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        Rect::new(left - 49.0, top, right + 101.0, bottom + 61.0),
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
        [0.0, 0.0],
        "the window is not at the right and bottom edges"
    );

    // The window does not get smaller than 360×240.
    let Rect {
        left,
        top,
        right,
        bottom,
    } = terminal_box(page).await?;
    drag(page, (left + 2.0, top + 2.0), (1439.0, 899.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        Rect::new(right - 360.0, bottom - 240.0, right, bottom),
        "the window is not 360×240 with the same right and bottom edges"
    );

    // The title bar still drags the smaller window.
    let grip = title_bar_grip(&terminal).await?;
    drag(page, grip, (grip.0 - 100.0, grip.1 - 100.0)).await?;
    assert_eq!(
        terminal_box(page).await?,
        Rect::new(right - 460.0, bottom - 340.0, right - 100.0, bottom - 100.0),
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
