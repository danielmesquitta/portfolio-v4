//! The math that drags and resizes the terminal window.

/// One drag of the window: from the press on the title bar to the release.
///
/// Every pair is (x, y) in pixels. An offset is the distance of the window
/// from where the layout puts it (see [`Anchor`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drag {
    /// The pointer that started the drag. Other pointers do not move the window.
    pub(crate) pointer_id: i32,
    /// Where the pointer was at the press.
    pointer: (f64, f64),
    /// The offset of the window at the press.
    origin: (f64, f64),
    /// The lowest offset that keeps the window in the viewport.
    min: (f64, f64),
    /// The highest offset that keeps the window in the viewport.
    max: (f64, f64),
}

impl Drag {
    /// Starts a drag. `window` is the box of the terminal window as (left,
    /// top, right, bottom), and `viewport` is the (width, height) of the page
    /// area. A window that already passes an edge cannot move on that axis.
    pub(crate) fn start(
        pointer_id: i32,
        pointer: (f64, f64),
        origin: (f64, f64),
        window: (f64, f64, f64, f64),
        viewport: (f64, f64),
    ) -> Self {
        let (left, top, right, bottom) = window;
        let room_right = (viewport.0 - right).max(0.0);
        let room_below = (viewport.1 - bottom).max(0.0);
        Self {
            pointer_id,
            pointer,
            origin,
            min: (origin.0 - left.max(0.0), origin.1 - top.max(0.0)),
            max: (origin.0 + room_right, origin.1 + room_below),
        }
    }

    /// The offset of the window when the pointer is at `pointer`.
    pub(crate) fn offset_at(&self, pointer: (f64, f64)) -> (f64, f64) {
        let x = self.origin.0 + pointer.0 - self.pointer.0;
        let y = self.origin.1 + pointer.1 - self.pointer.1;
        (
            x.clamp(self.min.0, self.max.0),
            y.clamp(self.min.1, self.max.1),
        )
    }
}

/// The smallest window a resize allows, in pixels (width, height). It still
/// shows the title bar and a few lines of 40 characters.
const MIN_SIZE: (f64, f64) = (360.0, 240.0);

/// A side of the window on one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The left side, or the top.
    Start,
    /// The right side, or the bottom.
    End,
}

/// A zone on the border of the window that resizes it: an edge or a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handle {
    Top,
    Right,
    Bottom,
    Left,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Handle {
    /// Every handle. The corners come last, so they sit above the ends of the
    /// edges on the page.
    pub(crate) const ALL: [Self; 8] = [
        Self::Top,
        Self::Right,
        Self::Bottom,
        Self::Left,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// The side this handle moves on the horizontal axis, if any.
    fn x(self) -> Option<Side> {
        match self {
            Self::Left | Self::TopLeft | Self::BottomLeft => Some(Side::Start),
            Self::Right | Self::TopRight | Self::BottomRight => Some(Side::End),
            Self::Top | Self::Bottom => None,
        }
    }

    /// The side this handle moves on the vertical axis, if any.
    fn y(self) -> Option<Side> {
        match self {
            Self::Top | Self::TopLeft | Self::TopRight => Some(Side::Start),
            Self::Bottom | Self::BottomLeft | Self::BottomRight => Some(Side::End),
            Self::Left | Self::Right => None,
        }
    }
}

/// The point of the window that the page layout holds in place. It decides how
/// far a resize must move the window so that the side across from the handle
/// stays where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    /// The browser keeps the window in the center of the viewport, as it does
    /// for a `<dialog>`. A new size alone moves both sides by half of the
    /// change.
    Center,
    /// The layout holds the top-left corner, as it does for a positioned box.
    /// A new size alone moves only the right and the bottom side.
    TopLeft,
}

/// The size of the window and its offset from where the layout puts it: the
/// center of the viewport, or the first place of its top-left corner (see
/// [`Anchor`]). Both are (x, y) in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placement {
    pub(crate) size: (f64, f64),
    pub(crate) offset: (f64, f64),
}

/// One resize of the window: from the press on a handle to the release.
///
/// Every pair is (x, y) in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Resize {
    /// The pointer that started the resize. Other pointers do not resize.
    pub(crate) pointer_id: i32,
    /// The handle under the pointer at the press.
    pub(crate) handle: Handle,
    /// Where the pointer was at the press.
    pub(crate) pointer: (f64, f64),
    /// The offset of the window at the press.
    pub(crate) origin: (f64, f64),
    /// The box of the window at the press: (left, top, right, bottom).
    pub(crate) window: (f64, f64, f64, f64),
    /// The (width, height) of the page area.
    pub(crate) viewport: (f64, f64),
    /// The point of the window that the layout holds in place.
    pub(crate) anchor: Anchor,
}

impl Resize {
    /// The size and the offset of the window when the pointer is at `pointer`.
    ///
    /// Only the sides of the handle move. A new size alone would also move
    /// other sides: which ones depends on the anchor. The offset moves the
    /// window back, so the side across from the handle stays.
    pub(crate) fn at(&self, pointer: (f64, f64)) -> Placement {
        let (left, top, right, bottom) = self.window;
        let (new_left, new_right) = stretch(
            self.handle.x(),
            (left, right),
            pointer.0 - self.pointer.0,
            self.viewport.0,
            MIN_SIZE.0,
        );
        let (new_top, new_bottom) = stretch(
            self.handle.y(),
            (top, bottom),
            pointer.1 - self.pointer.1,
            self.viewport.1,
            MIN_SIZE.1,
        );
        let moved = match self.anchor {
            Anchor::Center => (
                (new_left - left + new_right - right) / 2.0,
                (new_top - top + new_bottom - bottom) / 2.0,
            ),
            Anchor::TopLeft => (new_left - left, new_top - top),
        };
        Placement {
            size: (new_right - new_left, new_bottom - new_top),
            offset: (self.origin.0 + moved.0, self.origin.1 + moved.1),
        }
    }
}

/// Moves one side of the window by `delta` on one axis. `span` is the (start,
/// end) of the window on that axis.
///
/// The side stops at the edge of the viewport (0 or `limit`), and where the
/// window would be shorter than `min`. A window that is already past an edge,
/// or shorter than `min`, does not go further.
fn stretch(side: Option<Side>, span: (f64, f64), delta: f64, limit: f64, min: f64) -> (f64, f64) {
    let (start, end) = span;
    let min = min.min(end - start);
    match side {
        None => span,
        Some(Side::Start) => ((start + delta).clamp(start.min(0.0), end - min), end),
        Some(Side::End) => (start, (end + delta).clamp(start + min, end.max(limit))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A press at (500, 200) on an 800×520 window in the center of a 1440×900
    /// viewport. The window has 320 px of room on each side, and 190 px above
    /// and below.
    fn drag_from_center() -> Drag {
        Drag::start(
            1,
            (500.0, 200.0),
            (0.0, 0.0),
            (320.0, 190.0, 1120.0, 710.0),
            (1440.0, 900.0),
        )
    }

    #[test]
    fn the_window_follows_the_pointer() {
        assert_eq!(drag_from_center().offset_at((600.0, 150.0)), (100.0, -50.0));
    }

    #[test]
    fn the_window_stops_at_each_edge_of_the_viewport() {
        let drag = drag_from_center();
        assert_eq!(drag.offset_at((-2000.0, -2000.0)), (-320.0, -190.0));
        assert_eq!(drag.offset_at((4000.0, 4000.0)), (320.0, 190.0));
    }

    #[test]
    fn a_second_drag_starts_from_where_the_first_one_ended() {
        // The window is already 100 px right and 50 px up.
        let drag = Drag::start(
            1,
            (600.0, 150.0),
            (100.0, -50.0),
            (420.0, 140.0, 1220.0, 660.0),
            (1440.0, 900.0),
        );
        assert_eq!(drag.offset_at((600.0, 150.0)), (100.0, -50.0));
        assert_eq!(drag.offset_at((4000.0, -4000.0)), (320.0, -190.0));
    }

    #[test]
    fn a_window_larger_than_the_viewport_does_not_move() {
        let drag = Drag::start(
            1,
            (100.0, 20.0),
            (0.0, 0.0),
            (-10.0, -10.0, 410.0, 610.0),
            (400.0, 600.0),
        );
        assert_eq!(drag.offset_at((300.0, 300.0)), (0.0, 0.0));
    }

    /// A press at (1000, 500) on `handle` of an 800×520 window in the center
    /// of a 1440×900 viewport. The window has 320 px of room on each side, and
    /// 190 px above and below.
    fn resize_from_center(handle: Handle) -> Resize {
        Resize {
            pointer_id: 1,
            handle,
            pointer: (1000.0, 500.0),
            origin: (0.0, 0.0),
            window: (320.0, 190.0, 1120.0, 710.0),
            viewport: (1440.0, 900.0),
            anchor: Anchor::Center,
        }
    }

    /// The box of the window, (left, top, right, bottom), that `placement`
    /// gives in a 1440×900 viewport.
    fn window_box(placement: Placement) -> (f64, f64, f64, f64) {
        let left = (1440.0 - placement.size.0) / 2.0 + placement.offset.0;
        let top = (900.0 - placement.size.1) / 2.0 + placement.offset.1;
        (left, top, left + placement.size.0, top + placement.size.1)
    }

    #[test]
    fn the_right_edge_follows_the_pointer_and_the_left_edge_stays() {
        let placement = resize_from_center(Handle::Right).at((1100.0, 700.0));
        assert_eq!(placement.size, (900.0, 520.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1220.0, 710.0));
    }

    #[test]
    fn the_left_edge_follows_the_pointer_and_the_right_edge_stays() {
        let placement = resize_from_center(Handle::Left).at((900.0, 700.0));
        assert_eq!(placement.size, (900.0, 520.0));
        assert_eq!(window_box(placement), (220.0, 190.0, 1120.0, 710.0));
    }

    #[test]
    fn a_corner_moves_its_two_sides() {
        let placement = resize_from_center(Handle::TopRight).at((1050.0, 450.0));
        assert_eq!(window_box(placement), (320.0, 140.0, 1170.0, 710.0));
        let placement = resize_from_center(Handle::BottomLeft).at((950.0, 550.0));
        assert_eq!(window_box(placement), (270.0, 190.0, 1120.0, 760.0));
    }

    #[test]
    fn each_side_stops_at_the_edge_of_the_viewport() {
        let placement = resize_from_center(Handle::BottomRight).at((9000.0, 9000.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1440.0, 900.0));
        let placement = resize_from_center(Handle::TopLeft).at((-9000.0, -9000.0));
        assert_eq!(window_box(placement), (0.0, 0.0, 1120.0, 710.0));
    }

    #[test]
    fn the_window_stops_at_the_smallest_size() {
        let placement = resize_from_center(Handle::BottomRight).at((-9000.0, -9000.0));
        assert_eq!(placement.size, MIN_SIZE);
        assert_eq!(window_box(placement), (320.0, 190.0, 680.0, 430.0));
        let placement = resize_from_center(Handle::TopLeft).at((9000.0, 9000.0));
        assert_eq!(placement.size, MIN_SIZE);
        assert_eq!(window_box(placement), (760.0, 470.0, 1120.0, 710.0));
    }

    #[test]
    fn a_second_resize_starts_from_where_the_first_one_ended() {
        // The right edge is already 100 px further right.
        let resize = Resize {
            pointer_id: 1,
            handle: Handle::Bottom,
            pointer: (700.0, 710.0),
            origin: (50.0, 0.0),
            window: (320.0, 190.0, 1220.0, 710.0),
            viewport: (1440.0, 900.0),
            anchor: Anchor::Center,
        };
        let placement = resize.at((700.0, 760.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1220.0, 760.0));
    }

    /// A press at (1000, 500) on `handle` of a 640×556 window that the layout
    /// puts at (720, 156) in a 1440×900 viewport, as on the "not found" page.
    fn resize_from_top_left(handle: Handle) -> Resize {
        Resize {
            pointer_id: 1,
            handle,
            pointer: (1000.0, 500.0),
            origin: (0.0, 0.0),
            window: (720.0, 156.0, 1360.0, 712.0),
            viewport: (1440.0, 900.0),
            anchor: Anchor::TopLeft,
        }
    }

    /// The box of the window, (left, top, right, bottom), that `placement`
    /// gives to a window with its first place at (720, 156).
    fn anchored_box(placement: Placement) -> (f64, f64, f64, f64) {
        let left = 720.0 + placement.offset.0;
        let top = 156.0 + placement.offset.1;
        (left, top, left + placement.size.0, top + placement.size.1)
    }

    #[test]
    fn a_window_held_by_its_corner_keeps_its_place_when_the_right_or_bottom_moves() {
        let placement = resize_from_top_left(Handle::BottomRight).at((1050.0, 540.0));
        assert_eq!(placement.offset, (0.0, 0.0));
        assert_eq!(anchored_box(placement), (720.0, 156.0, 1410.0, 752.0));
    }

    #[test]
    fn a_window_held_by_its_corner_moves_by_the_whole_change_of_the_left_or_top() {
        let placement = resize_from_top_left(Handle::TopLeft).at((900.0, 450.0));
        assert_eq!(placement.offset, (-100.0, -50.0));
        assert_eq!(anchored_box(placement), (620.0, 106.0, 1360.0, 712.0));
    }

    #[test]
    fn a_second_resize_of_a_window_held_by_its_corner_starts_from_the_first() {
        // The window is already 100 px to the left of its first place.
        let resize = Resize {
            origin: (-100.0, 0.0),
            window: (620.0, 156.0, 1260.0, 712.0),
            ..resize_from_top_left(Handle::Left)
        };
        let placement = resize.at((1040.0, 500.0));
        assert_eq!(placement.offset, (-60.0, 0.0));
        assert_eq!(placement.size, (600.0, 556.0));
    }

    #[test]
    fn a_window_smaller_than_the_smallest_size_does_not_shrink() {
        let resize = Resize {
            pointer_id: 1,
            handle: Handle::BottomRight,
            pointer: (340.0, 220.0),
            origin: (0.0, 0.0),
            window: (20.0, 20.0, 340.0, 220.0),
            viewport: (360.0, 240.0),
            anchor: Anchor::Center,
        };
        assert_eq!(resize.at((0.0, 0.0)).size, (320.0, 200.0));
    }
}
