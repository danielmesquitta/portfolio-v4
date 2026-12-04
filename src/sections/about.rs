//! Who I am: the bento grid on the white ground.

use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::components::site::cards::TagList;
use crate::components::site::layout::{Ground, Section};
use crate::components::site::reveal::reveal;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::STACK;

/// The photo and its smaller copy, for the browser to choose from.
const PHOTO_SRCSET: &str = "/images/about-photo-600.webp 600w, /images/about-photo.webp 900w";

/// How wide the photo is on the page. Desktop: the tile is two rows tall, 584
/// px or more, and the square photo fills that height. Phone: the window minus
/// the 20 px of section padding on each side.
const PHOTO_SIZES: &str = "(min-width: 64rem) 584px, calc(100vw - 2.5rem)";

/// One rounded tile of the bento grid. It rises when it scrolls into view. A
/// `lg:[--i:1]` in `class` delays it, so a desktop row enters from left to right.
#[component]
fn Tile(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            use:reveal
            class=tw_merge!(
                "rise flex flex-col gap-8 rounded-lg bg-card p-6 lg:justify-between lg:gap-6 lg:p-8",
                class
            )
        >
            {children()}
        </div>
    }
}

/// The small grey name at the top of a tile.
#[component]
fn TileName(children: Children) -> impl IntoView {
    view! { <h3 class="type-label text-muted-foreground">{children()}</h3> }
}

/// A small Brazilian flag, after the country name. An image file, because
/// Windows shows the letters "BR" for the flag emoji. The word next to it names
/// the country, so the alt text is empty and screen readers skip it.
#[component]
fn BrazilFlag() -> impl IntoView {
    view! {
        <img
            src="/images/flag-brazil.svg"
            alt=""
            width="1000"
            height="700"
            loading="lazy"
            decoding="async"
            class="mb-[0.05em] h-[0.6em] w-auto shrink-0 rounded-xs"
        />
    }
}

/// One language and its level.
#[component]
fn LanguageRow(#[prop(into)] name: ViewFn, #[prop(into)] level: ViewFn) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between">
            <dt class="type-label-lg">{name.run()}</dt>
            <dd class="type-small text-muted-foreground">{level.run()}</dd>
        </div>
    }
}

#[component]
pub(crate) fn About() -> impl IntoView {
    let i18n = use_i18n();
    let stack = Signal::derive(|| STACK.iter().map(ToString::to_string).collect());

    view! {
        <Section id="about" ground=Ground::Paper labelledby="about-heading">
            <h2 use:reveal id="about-heading" class="rise type-display">
                {t!(i18n, about.heading)}
            </h2>
            // Phone: one column, in reading order. Desktop: a 4 × 3 grid. The
            // photo spans two rows, the bio two columns, Teaching the full row.
            <div class="grid gap-4 lg:grid-cols-4 lg:grid-rows-[repeat(3,minmax(280px,auto))] lg:gap-6">
                <div
                    use:reveal
                    class="rise aspect-square overflow-hidden rounded-lg bg-card lg:row-span-2 lg:aspect-auto"
                >
                    <img
                        src="/images/about-photo.webp"
                        srcset=PHOTO_SRCSET
                        sizes=PHOTO_SIZES
                        alt=move || t_string!(i18n, about.photo_alt)
                        width="900"
                        height="900"
                        loading="lazy"
                        decoding="async"
                        class="size-full object-cover"
                    />
                </div>
                <Tile class="lg:col-span-2 lg:justify-end lg:[--i:1]">
                    <p class="type-body lg:type-lead">{t!(i18n, about.bio)}</p>
                </Tile>
                <Tile class="ground-dark bg-background text-foreground lg:col-start-4 lg:row-start-1 lg:[--i:3]">
                    <TileName>{t!(i18n, about.now)}</TileName>
                    <div class="flex flex-col gap-2 lg:gap-4">
                        <p class="type-label-lg">{t!(i18n, about.now_role)}</p>
                        <p class="type-small text-muted-foreground">{t!(i18n, about.now_study)}</p>
                    </div>
                </Tile>
                <Tile class="lg:col-start-2 lg:row-start-2 lg:[--i:1]">
                    <TileName>{t!(i18n, about.languages)}</TileName>
                    <dl class="flex flex-col gap-3">
                        <LanguageRow
                            name=move || t!(i18n, about.portuguese)
                            level=move || t!(i18n, about.native)
                        />
                        <LanguageRow
                            name=move || t!(i18n, about.english)
                            level=move || t!(i18n, about.fluent)
                        />
                        <LanguageRow
                            name=move || t!(i18n, about.spanish)
                            level=move || t!(i18n, about.intermediate)
                        />
                    </dl>
                </Tile>
                <Tile class="lg:col-start-3 lg:row-start-2 lg:[--i:2]">
                    <TileName>{t!(i18n, about.location)}</TileName>
                    <div class="flex flex-col gap-2">
                        <p class="type-heading flex flex-wrap items-baseline gap-x-[0.2em] gap-y-2">
                            {t!(i18n, about.country)}
                            <BrazilFlag />
                        </p>
                        <p class="type-small text-muted-foreground">{t!(i18n, about.remote_since)}</p>
                    </div>
                </Tile>
                <Tile class="lg:col-start-4 lg:row-start-2 lg:[--i:3]">
                    <TileName>{t!(i18n, about.stack)}</TileName>
                    <TagList tags=stack />
                </Tile>
                <Tile class="ground-dark bg-primary-600 text-foreground lg:col-span-4">
                    <h3 class="type-label">{t!(i18n, about.teaching)}</h3>
                    <div class="flex flex-col gap-8 lg:flex-row lg:items-end lg:gap-6">
                        <div class="flex flex-1 flex-col gap-2">
                            <h4 class="type-label">{t!(i18n, about.at_reddit)}</h4>
                            <p class="type-lead">{t!(i18n, about.at_reddit_text)}</p>
                        </div>
                        <div class="flex flex-1 flex-col gap-2">
                            <h4 class="type-label">{t!(i18n, about.on_linkedin)}</h4>
                            <p class="type-lead">{t!(i18n, about.on_linkedin_text)}</p>
                        </div>
                    </div>
                </Tile>
            </div>
        </Section>
    }
}
