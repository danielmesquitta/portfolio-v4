//! The layout of the home page and its motion.

use std::time::Duration;

use e2e::rect::{Rect, settled};
use e2e::ui::window_size;
use e2e::{Device, Motion, Session, Settings};
use playwright_rs::{Result, Viewport, expect};
use rstest::rstest;

use crate::PRINCIPLE;

/// The four numbers of "What I believe", such as "≈$5M".
const STAT_NUMBERS: &str = "section[aria-labelledby=belief-heading] ul > li > p:first-child";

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
///
/// The numbers never wrap (`white-space: nowrap`), so a number that is too
/// wide passes the edge of its column. A number that did wrap would be taller
/// than the others.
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
        session.wait_for_fonts().await?;
        for &width in widths {
            page.set_viewport_size(Viewport { width, height: 900 })
                .await?;
            let numbers = page.locator(STAT_NUMBERS).all().await?;
            assert_eq!(numbers.len(), 4, "numbers on {path} at {width}px");
            let mut boxes = Vec::with_capacity(numbers.len());
            for number in &numbers {
                let text = number.text_content().await?.unwrap_or_default();
                let column = Rect::of(number).await?;
                // The count is an inline box, as wide as its text.
                let value = settled(&number.locator("span").first()).await?;
                boxes.push((text.trim().to_owned(), column, value));
            }
            let shortest = boxes
                .iter()
                .map(|(_, column, _)| column.height())
                .fold(f64::INFINITY, f64::min);
            let broken: Vec<String> = boxes
                .iter()
                .filter_map(|(text, column, value)| {
                    let mut problems = Vec::new();
                    if column.height() > shortest + 1.0 {
                        problems.push(format!(
                            "{:.0}px taller than the others",
                            column.height() - shortest
                        ));
                    }
                    if !column.contains_horizontally(value, 0.5) {
                        problems.push(format!("{:.1}px too wide", value.width() - column.width()));
                    }
                    (!problems.is_empty()).then(|| format!("{text}: {}", problems.join(", ")))
                })
                .collect();
            assert!(
                broken.is_empty(),
                "numbers that do not fit on {path} at {width}px: {broken:?}"
            );
        }
    }
    session.close().await
}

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
    // The Go bar is the second bar. The animation name stays on the bar after
    // the animation ends, so the check does not depend on how fast the page
    // loads.
    expect(page.locator(".bar-grow").nth(1))
        .to_have_css("animation-name", "bar-grow")
        .await?;
    session.close().await
}

/// A wheel turn to the right must not move the page. If anything were wider
/// than the window, the page would scroll sideways, and the headline with it.
#[rstest]
#[case::desktop(Device::Desktop)]
#[case::phone(Device::Phone)]
#[tokio::test]
async fn the_page_never_scrolls_sideways(#[case] device: Device) -> Result<()> {
    let session = Session::start(device).await?;
    let page = session.page();
    let (_, height) = window_size(page);
    for path in ["/", "/pt", "/es"] {
        session.open(path).await?;
        let headline = page.locator("h1");
        let before = settled(&headline).await?;
        // At the left edge, in the middle: on the hero, and on no part that
        // scrolls sideways itself, such as the post cards.
        let mouse = page.mouse();
        mouse.move_to(5.0, height / 2.0, None).await?;
        mouse.wheel(600.0, 0.0).await?;
        let after = settled(&headline).await?;
        assert_eq!(
            after, before,
            "the page scrolled sideways on {path}: the headline moved"
        );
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
            let mut clipped = Vec::new();
            for card in page.locator(".deck > li > div").all().await? {
                let article = card.locator("article");
                if article.count().await? == 0 {
                    continue;
                }
                let card_box = Rect::of(&card).await?;
                let article_box = Rect::of(&article).await?;
                let last = Rect::of(&article.locator(":scope > :last-child")).await?;
                let overflow =
                    (article_box.bottom - card_box.bottom).max(last.bottom - card_box.bottom);
                if overflow > 1.0 {
                    let title = article
                        .locator("h3")
                        .text_content()
                        .await?
                        .unwrap_or_else(|| "?".to_owned());
                    clipped.push(format!("{title}: +{overflow:.0}px"));
                }
            }
            assert!(
                clipped.is_empty(),
                "work card overflow on {path} at {width}px: {clipped:?}"
            );
        }
    }
    session.close().await
}
