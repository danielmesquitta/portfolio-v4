//! When the phone bar hides and returns while the reader scrolls.

/// How far the reader must scroll, in pixels, before the phone bar hides or
/// returns. A smaller move is noise, such as a finger that rests on the screen.
const BAR_SCROLL_STEP: f64 = 8.0;

/// The phone bar always shows this close, in pixels, to the top and to the
/// end of the page.
const BAR_EDGE: f64 = 80.0;

/// Where the phone bar stands while the reader scrolls: out of view on the way
/// down, back in view on the way up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BarScroll {
    /// The scroll offset at the last change of direction, or the last one
    /// near an edge of the page. A slow scroll adds up from here.
    anchor: f64,
    pub(crate) hidden: bool,
}

impl BarScroll {
    /// The state after a scroll to offset `y`. `max_y` is the largest offset
    /// the page can reach.
    pub(crate) fn after(self, y: f64, max_y: f64) -> Self {
        if y < BAR_EDGE || y > max_y - BAR_EDGE {
            return Self {
                anchor: y,
                hidden: false,
            };
        }
        let moved = y - self.anchor;
        if moved.abs() <= BAR_SCROLL_STEP {
            return self;
        }
        Self {
            anchor: y,
            hidden: moved > 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long page: the bar can hide between 80 and 4920.
    const MAX_Y: f64 = 5000.0;

    fn scroll(from: BarScroll, offsets: &[f64]) -> BarScroll {
        offsets.iter().fold(from, |state, y| state.after(*y, MAX_Y))
    }

    #[test]
    fn the_bar_shows_at_the_top_of_the_page() {
        assert!(!scroll(BarScroll::default(), &[0.0, 40.0, 79.0]).hidden);
    }

    #[test]
    fn a_scroll_down_hides_the_bar_and_a_scroll_up_returns_it() {
        let down = scroll(BarScroll::default(), &[60.0, 200.0, 400.0]);
        assert!(down.hidden, "the bar stayed after a scroll down");
        let up = scroll(down, &[380.0]);
        assert!(!up.hidden, "the bar stayed away after a scroll up");
    }

    #[test]
    fn a_small_move_changes_nothing() {
        let down = scroll(BarScroll::default(), &[60.0, 400.0]);
        assert!(scroll(down, &[396.0]).hidden);
        let up = scroll(down, &[300.0]);
        assert!(!scroll(up, &[304.0]).hidden);
    }

    #[test]
    fn a_slow_scroll_adds_up() {
        // Each step is under the threshold, but together they pass it.
        let up = scroll(BarScroll::default(), &[60.0, 400.0, 300.0]);
        assert!(scroll(up, &[303.0, 306.0, 309.0]).hidden);
    }

    #[test]
    fn the_bar_returns_at_the_end_of_the_page() {
        let down = scroll(BarScroll::default(), &[60.0, 4000.0]);
        assert!(down.hidden);
        assert!(!scroll(down, &[4950.0]).hidden);
    }
}
