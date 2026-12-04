//! Which post cards of the carousel are in view.

/// Card width plus gap, in pixels: 410 + 24 on desktop, 280 + 16 on a phone.
pub(crate) const STEP_DESKTOP: f64 = 434.0;
pub(crate) const STEP_PHONE: f64 = 296.0;

/// Which cards are in view: `first` and `last` count from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Visible {
    pub(crate) first: usize,
    pub(crate) last: usize,
}

/// Works out which cards are in view from the scroll offset, the visible
/// width of the track, and the width of one card plus its gap.
pub(crate) fn visible_cards(offset: f64, width: f64, step: f64, total: usize) -> Visible {
    let to_count = |value: f64| -> usize {
        // The values are small, positive, and already rounded.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::as_conversions,
            reason = "a rounded, non-negative card count far below usize::MAX"
        )]
        let count = value.max(0.0) as usize;
        count
    };
    let first = to_count((offset / step).round()) + 1;
    // A card counts as in view when at least a quarter of it shows.
    let in_view = to_count(((width + step * 0.75) / step).floor()).max(1);
    let first = first.min(total);
    Visible {
        first,
        last: (first + in_view - 1).min(total),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_shows_three_cards_at_the_start() {
        // 1280 px of track at 434 px per card: three cards in view.
        assert_eq!(
            visible_cards(0.0, 1280.0, STEP_DESKTOP, 6),
            Visible { first: 1, last: 3 }
        );
    }

    #[test]
    fn phone_shows_one_card() {
        assert_eq!(
            visible_cards(0.0, 350.0, STEP_PHONE, 6),
            Visible { first: 1, last: 1 }
        );
        assert_eq!(
            visible_cards(STEP_PHONE * 2.0, 350.0, STEP_PHONE, 6),
            Visible { first: 3, last: 3 }
        );
    }

    #[test]
    fn the_last_card_never_passes_the_total() {
        assert_eq!(
            visible_cards(STEP_DESKTOP * 3.0, 1280.0, STEP_DESKTOP, 6),
            Visible { first: 4, last: 6 }
        );
        assert_eq!(
            visible_cards(10_000.0, 1280.0, STEP_DESKTOP, 6),
            Visible { first: 6, last: 6 }
        );
    }
}
