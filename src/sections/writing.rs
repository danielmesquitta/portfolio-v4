//! Writing: the most liked LinkedIn posts in a carousel, and a search field
//! that opens LinkedIn's search for the rest.

use std::fmt::Write as _;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos_use::{
    ScrollBehavior, UseScrollOptions, UseScrollReturn, use_element_size, use_media_query,
    use_scroll_with_options,
};

use crate::components::site::button::{ButtonSize, ButtonVariant, ROUND_SUBMIT, button_class};
use crate::components::site::cards::PostCard;
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::layout::Section;
use crate::components::site::reveal::reveal;
use crate::data::{LINKEDIN_MEMBER_ID, LINKEDIN_POSTS_URL, LINKEDIN_SEARCH_URL, POSTS};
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

/// The `origin` value LinkedIn puts in the address of a filtered search.
const SEARCH_ORIGIN: &str = "FACETED_SEARCH";

/// The id of the hint line, which the search field names as its description.
const HINT_ID: &str = "post-search-hint";

/// The `fromMember` value: a JSON list with Daniel's member id.
fn from_member() -> String {
    format!(r#"["{LINKEDIN_MEMBER_ID}"]"#)
}

/// Writes every byte as `%XX`, except letters, digits, and `-`, `_`, `.`,
/// `~`. A space becomes `%20`, the form LinkedIn writes itself.
fn percent_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// The LinkedIn address that lists Daniel's posts about `query`.
pub(crate) fn linkedin_search_url(query: &str) -> String {
    format!(
        "{LINKEDIN_SEARCH_URL}?keywords={}&origin={SEARCH_ORIGIN}&fromMember={}",
        percent_encode(query.trim()),
        percent_encode(&from_member()),
    )
}

/// The search bar: a field and a round button in one pill, with a hint line
/// under it that says to search by keyword. A search opens LinkedIn's results
/// for Daniel's posts in a new tab.
///
/// It is a plain form that points at LinkedIn, so it works without
/// JavaScript. With JavaScript, the submit handler opens the address itself.
/// The form would write a space as `+`, and the handler writes `%20`, as
/// LinkedIn does.
#[component]
fn PostSearch() -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let query = RwSignal::new(String::new());

    // The server cannot know what the field holds, so it renders the button
    // enabled. After a reload the browser can put the old text back before
    // this code runs, so the first value comes from the field itself.
    let mounted = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(input) = field.get() {
            query.set(input.value());
        }
        mounted.set(true);
    });

    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let words = query.get_untracked();
        if words.trim().is_empty() {
            return;
        }
        // A blocked pop-up returns no window. There is nothing to do then.
        let _ = window().open_with_url_and_target_and_features(
            &linkedin_search_url(&words),
            "_blank",
            "noopener,noreferrer",
        );
    };

    view! {
        // The wrapper has the width, so the bar and the hint shrink together
        // in a narrow desktop window.
        <div class="flex min-w-0 flex-col gap-3 lg:w-90">
            <form
                role="search"
                method="get"
                action=LINKEDIN_SEARCH_URL
                target="_blank"
                on:submit=on_submit
                // The border is 1 px, so 3 px of padding keeps the button 4 px
                // from the edge on its three sides. The border turns blue and
                // doubles when the field has the keyboard focus.
                class="flex h-13 w-full min-w-0 items-center gap-3 rounded-full border border-input pr-[3px] pl-6 transition-colors has-[input:focus-visible]:border-ring has-[input:focus-visible]:shadow-[inset_0_0_0_1px_var(--ring)]"
                // Leptos has no `rel` for a form in its markup, so it is spread in.
                {..leptos::attr::rel("noopener noreferrer")}
            >
                <input
                    node_ref=field
                    type="text"
                    name="keywords"
                    // Without JavaScript, Enter in an empty field opens nothing.
                    required=true
                    autocomplete="off"
                    // A phone keyboard shows "Search" on its Enter key.
                    enterkeyhint="search"
                    aria-label=move || t_string!(i18n, writing.search_label)
                    aria-describedby=HINT_ID
                    placeholder=move || t_string!(i18n, writing.search_placeholder)
                    on:input=move |event| query.set(event_target_value(&event))
                    // `peer` lets the button dim while the placeholder shows. A
                    // placeholder wider than the field ends with "…".
                    class="peer min-w-0 flex-1 bg-transparent type-body text-ellipsis outline-none placeholder:text-muted-foreground"
                />
                <input type="hidden" name="origin" value=SEARCH_ORIGIN />
                <input type="hidden" name="fromMember" value=from_member() />
                <button
                    type="submit"
                    aria-label=move || t_string!(i18n, writing.search_submit)
                    disabled=move || mounted.get() && query.with(|words| words.trim().is_empty())
                    // The `peer-placeholder-shown` classes give the disabled look
                    // before the page is interactive, and without JavaScript.
                    class=format!(
                        "{ROUND_SUBMIT} peer-placeholder-shown:pointer-events-none peer-placeholder-shown:opacity-50",
                    )
                >
                    <Icon name=IconName::Search class="size-[18px]" />
                </button>
            </form>
            // 25 px: the bar's 1 px border and its 24 px of padding, so the hint
            // starts under the first letter in the field.
            <p id=HINT_ID class="pl-[25px] type-small text-muted-foreground">
                {t!(i18n, writing.search_hint)}
            </p>
        </div>
    }
}

/// The post search, the "See all posts" link, the position text, and the
/// arrow buttons.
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
        <div class="flex flex-col-reverse gap-6 lg:flex-row lg:items-start lg:justify-between">
            // `min-w-0` lets the search bar shrink in a narrow desktop window,
            // where a long "See all" label needs the room. The hint under the
            // bar makes this side taller, so the row lines up at the top.
            <div class="flex min-w-0 flex-col gap-6 lg:flex-row lg:items-start">
                <PostSearch />
                <a
                    href=LINKEDIN_POSTS_URL
                    target="_blank"
                    rel="noopener noreferrer"
                    class=button_class(ButtonVariant::Line, ButtonSize::Pill, "w-full lg:w-auto")
                >
                    {t!(i18n, writing.see_all)}
                </a>
            </div>
            // This group keeps its width, so the search bar gives up the room
            // and the position text stays on one line.
            <div class="flex items-center justify-between gap-4 lg:shrink-0">
                <p class="type-small whitespace-nowrap text-muted-foreground" aria-live="polite">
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
    fn a_search_opens_linkedin_with_only_daniels_posts() {
        assert_eq!(
            linkedin_search_url("rate limiting"),
            "https://www.linkedin.com/search/results/content/?keywords=rate%20limiting&origin=FACETED_SEARCH&fromMember=%5B%22ACoAAC8LPFIBVgunf77t7edV6htZvpGL11bjvE8%22%5D"
        );
    }

    #[test]
    fn a_search_drops_the_spaces_around_the_words() {
        assert_eq!(
            linkedin_search_url("  go  "),
            linkedin_search_url("go"),
            "spaces around the words changed the address"
        );
    }

    #[test]
    fn a_search_encodes_symbols_and_accents() {
        // `&`, `+`, and `#` would otherwise end or change the `keywords` value.
        assert_eq!(percent_encode("a&b+c#d"), "a%26b%2Bc%23d");
        assert_eq!(percent_encode("migração"), "migra%C3%A7%C3%A3o");
        assert_eq!(percent_encode("go-1.22_x~"), "go-1.22_x~");
    }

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
