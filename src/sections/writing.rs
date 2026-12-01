//! Writing: the most liked LinkedIn posts in a carousel.

use leptos::html;
use leptos::prelude::*;
use leptos_use::{
    ScrollBehavior, UseScrollOptions, UseScrollReturn, use_element_size, use_media_query,
    use_scroll_with_options,
};

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::cards::PostCard;
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::layout::Section;
use crate::components::site::reveal::reveal;
use crate::data::{LINKEDIN_POSTS_URL, POSTS};
use crate::i18n::{t, t_string, use_i18n};
use crate::locale::{MonthStyle, group_digits, month_year};

/// Card width plus gap, in pixels: 410 + 24 on desktop, 280 + 16 on a phone.
const STEP_DESKTOP: f64 = 434.0;
const STEP_PHONE: f64 = 296.0;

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

/// The "See all posts" link, the position text, and the arrow buttons.
#[component]
fn CarouselControls(
    #[prop(into)] position: Signal<String>,
    #[prop(into)] at_start: Signal<bool>,
    #[prop(into)] at_end: Signal<bool>,
    on_back: Callback<()>,
    on_forward: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let arrow_class = |off: bool| {
        button_class(
            ButtonVariant::Line,
            ButtonSize::Round,
            if off {
                "border-border opacity-50 pointer-events-none"
            } else {
                // `group` lets the arrow icon move under the pointer.
                "group"
            },
        )
    };

    view! {
        <div class="flex flex-col-reverse gap-6 lg:flex-row lg:items-center lg:justify-between">
            <a
                href=LINKEDIN_POSTS_URL
                target="_blank"
                rel="noopener noreferrer"
                class=button_class(ButtonVariant::Line, ButtonSize::Pill, "w-full lg:w-auto")
            >
                {t!(i18n, writing.see_all)}
            </a>
            <div class="flex items-center justify-between gap-4">
                <p class="type-small text-muted-foreground" aria-live="polite">
                    {position}
                </p>
                <div class="flex items-center gap-3 lg:gap-4">
                    <button
                        type="button"
                        aria-label=move || t_string!(i18n, writing.previous)
                        aria-disabled=move || at_start.get().then_some("true")
                        on:click=move |_| on_back.run(())
                        class=move || arrow_class(at_start.get())
                    >
                        <Icon
                            name=IconName::ArrowLeft
                            class="size-5 transition-transform motion-safe:group-hover:-translate-x-0.5"
                        />
                    </button>
                    <button
                        type="button"
                        aria-label=move || t_string!(i18n, writing.next)
                        aria-disabled=move || at_end.get().then_some("true")
                        on:click=move |_| on_forward.run(())
                        class=move || arrow_class(at_end.get())
                    >
                        <Icon
                            name=IconName::ArrowRight
                            class="size-5 transition-transform motion-safe:group-hover:translate-x-0.5"
                        />
                    </button>
                </div>
            </div>
        </div>
    }
}

/// The scrolling track of post cards and its controls.
#[component]
fn PostCarousel() -> impl IntoView {
    let i18n = use_i18n();
    let total = POSTS.len();

    let track = NodeRef::<html::Ul>::new();
    let desktop = use_media_query("(min-width: 64rem)");
    let reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");
    let UseScrollReturn {
        x,
        set_x,
        arrived_state,
        ..
    } = use_scroll_with_options(
        track,
        UseScrollOptions::default().behavior(Signal::derive(move || {
            if reduced_motion.get() {
                ScrollBehavior::Auto
            } else {
                ScrollBehavior::Smooth
            }
        })),
    );
    let width = use_element_size(track).width;

    // The server cannot measure the track, so until the page has hydrated it
    // shows the first card only. This keeps the first browser render equal to
    // the server HTML.
    let mounted = RwSignal::new(false);
    Effect::new(move |_| mounted.set(true));

    let step = move || {
        if desktop.get() {
            STEP_DESKTOP
        } else {
            STEP_PHONE
        }
    };
    let visible = Memo::new(move |_| {
        if mounted.get() {
            visible_cards(x.get(), width.get(), step(), total)
        } else {
            Visible { first: 1, last: 1 }
        }
    });
    let position = Signal::derive(move || {
        let Visible { first, last } = visible.get();
        if first == last {
            t_string!(i18n, writing.position_one, first = first, total = total)
        } else {
            t_string!(
                i18n,
                writing.position_range,
                first = first,
                last = last,
                total = total
            )
        }
    });
    let set_x_back = set_x.clone();
    let on_back = Callback::new(move |()| set_x_back(x.get_untracked() - step()));
    let on_forward = Callback::new(move |()| set_x(x.get_untracked() + step()));

    let cards = POSTS
        .iter()
        .enumerate()
        .map(|(index, post)| {
            let post = *post;
            let date = move |style| month_year(i18n.get_locale(), post.year, post.month, style);
            view! {
                <PostCard
                    index=index
                    title=post.title
                    url=post.url
                    cover=post.cover
                    likes=move || group_digits(i18n.get_locale(), post.likes)
                    comments=move || group_digits(i18n.get_locale(), post.comments)
                    date_long=move || date(MonthStyle::Long)
                    date_short=move || date(MonthStyle::Short)
                />
            }
        })
        .collect_view();

    view! {
        <div class="flex flex-col gap-8 lg:gap-10">
            // The track runs to the edges of the window, and its padding lines
            // the first card up with the content column. `relative` makes the
            // track the containing block of the cards' screen-reader labels
            // (`sr-only` is absolutely positioned), so it clips them too.
            <ul
                node_ref=track
                use:reveal
                class="relative -mx-5 flex snap-x snap-mandatory scroll-px-5 gap-4 overflow-x-auto px-5 [scrollbar-width:none] lg:-mx-20 lg:scroll-px-20 lg:gap-6 lg:px-20"
            >
                {cards}
            </ul>
            <CarouselControls
                position=position
                at_start=move || !mounted.get() || arrived_state.get().left
                at_end=move || mounted.get() && arrived_state.get().right
                on_back=on_back
                on_forward=on_forward
            />
        </div>
    }
}

#[component]
pub(crate) fn Writing() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section id="writing" labelledby="writing-heading">
            <div
                use:reveal
                class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between lg:gap-12"
            >
                <h2 id="writing-heading" class="rise type-display">{t!(i18n, writing.heading)}</h2>
                <p class="rise type-lead text-muted-foreground [--i:1] lg:max-w-[410px]">
                    {t!(i18n, writing.intro)}
                </p>
            </div>
            <PostCarousel />
        </Section>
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
