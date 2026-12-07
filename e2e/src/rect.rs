//! The boxes of elements on the page, read with Playwright's `bounding_box`.
//!
//! The tests measure the layout in Rust with these boxes, so they run no
//! JavaScript of their own in the page.

use std::time::Duration;

use playwright_rs::{BoundingBox, Error, Locator, Result};

/// How long [`settled`] waits between two reads of a box.
const SETTLE_STEP: Duration = Duration::from_millis(100);

/// How many reads [`settled`] makes before it gives up: 5 seconds in all, as
/// long as an assertion waits.
const SETTLE_READS: u32 = 50;

/// The box of an element in CSS pixels, from the top-left corner of the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// The distance from the left edge of the window to the left edge of the box.
    pub left: f64,
    /// The distance from the top of the window to the top of the box.
    pub top: f64,
    /// The distance from the left edge of the window to the right edge of the box.
    pub right: f64,
    /// The distance from the top of the window to the bottom of the box.
    pub bottom: f64,
}

impl From<BoundingBox> for Rect {
    fn from(bounds: BoundingBox) -> Self {
        Self {
            left: bounds.x,
            top: bounds.y,
            right: bounds.x + bounds.width,
            bottom: bounds.y + bounds.height,
        }
    }
}

impl Rect {
    /// A box with these four edges.
    #[must_use]
    pub fn new(left: f64, top: f64, right: f64, bottom: f64) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Reads the box of the one element that `locator` finds.
    ///
    /// # Errors
    ///
    /// Fails when the locator finds no element or more than one, or when the
    /// element has no box because it is hidden.
    pub async fn of(locator: &Locator) -> Result<Self> {
        locator
            .bounding_box()
            .await?
            .map(Self::from)
            .ok_or_else(|| Error::ElementNotFound(format!("{} has no box", locator.selector())))
    }

    /// The width of the box.
    #[must_use]
    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    /// The height of the box.
    #[must_use]
    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }

    /// The same box, moved `x` pixels to the right and `y` pixels down.
    #[must_use]
    pub fn moved(&self, x: f64, y: f64) -> Self {
        Self::new(self.left + x, self.top + y, self.right + x, self.bottom + y)
    }

    /// The same box, larger by `x` pixels on the left and right, and by `y`
    /// pixels on the top and bottom.
    #[must_use]
    pub fn grown(&self, x: f64, y: f64) -> Self {
        Self::new(self.left - x, self.top - y, self.right + x, self.bottom + y)
    }

    /// Whether `inner` lies inside this box from left to right. `tolerance`
    /// allows for the parts of a pixel that the browser rounds.
    #[must_use]
    pub fn contains_horizontally(&self, inner: &Rect, tolerance: f64) -> bool {
        inner.left >= self.left - tolerance && inner.right <= self.right + tolerance
    }

    /// Whether the two boxes share any area. Boxes that only touch do not.
    #[must_use]
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.left < other.right
            && self.right > other.left
            && self.top < other.bottom
            && self.bottom > other.top
    }
}

/// Reads the box of the element until it stops moving: three reads in a row,
/// 100 ms apart, give the same box. Use it after a scroll or an animation.
///
/// # Errors
///
/// Fails when the element has no box (see [`Rect::of`]), or when the box still
/// moves after 5 seconds.
pub async fn settled(locator: &Locator) -> Result<Rect> {
    let mut last = Rect::of(locator).await?;
    let mut same = 0;
    for _ in 0..SETTLE_READS {
        tokio::time::sleep(SETTLE_STEP).await;
        let now = Rect::of(locator).await?;
        if now == last {
            same += 1;
            if same == 2 {
                return Ok(now);
            }
        } else {
            same = 0;
        }
        last = now;
    }
    Err(Error::Timeout(format!(
        "{} still moved after 5 seconds: {last:?}",
        locator.selector()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_converts_to_its_four_edges() {
        // The struct is `#[non_exhaustive]`, so it is built as Playwright
        // sends it.
        let bounds: BoundingBox = serde_json::from_value(serde_json::json!({
            "x": 10.0, "y": 20.0, "width": 30.0, "height": 40.0,
        }))
        .unwrap();
        assert_eq!(Rect::from(bounds), Rect::new(10.0, 20.0, 40.0, 60.0));
    }

    #[test]
    fn boxes_that_only_touch_do_not_overlap() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(!a.overlaps(&Rect::new(10.0, 0.0, 20.0, 10.0)));
        assert!(a.overlaps(&Rect::new(9.0, 9.0, 20.0, 20.0)));
    }

    #[test]
    fn a_box_contains_another_within_the_tolerance() {
        let outer = Rect::new(0.0, 0.0, 100.0, 10.0);
        assert!(outer.contains_horizontally(&Rect::new(-0.4, 0.0, 100.4, 10.0), 0.5));
        assert!(!outer.contains_horizontally(&Rect::new(0.0, 0.0, 101.0, 10.0), 0.5));
    }
}
