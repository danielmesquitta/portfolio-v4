//! The repeated pieces of the home page: work cards, education rows, post cards.

use leptos::prelude::*;
use tw_merge::tw_merge;

use super::icon::{Icon, IconName};
use super::reveal::reveal;
use crate::components::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::components::ui::card::Card;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::cards::srcset::work_image_srcset;
use crate::logic::data::Company;

/// A row of outlined technology tags. Renders nothing for an empty list.
#[component]
pub(crate) fn TagList(
    #[prop(into)] tags: Signal<Vec<String>>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] tag_class: String,
) -> impl IntoView {
    move || {
        let tags = tags.get();
        if tags.is_empty() {
            return None;
        }
        let tag_class = tag_class.clone();
        Some(view! {
            <ul class=tw_merge!("flex flex-wrap gap-2", class.clone())>
                {tags
                    .into_iter()
                    .map(|tag| {
                        view! {
                            <li>
                                <Badge
                                    variant=BadgeVariant::Tag
                                    size=BadgeSize::Tag
                                    class=tag_class.clone()
                                >
                                    {tag}
                                </Badge>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        })
    }
}

/// The size of every work card image file, in pixels. It is twice the desktop
/// image panel (760×640), so the image stays sharp on a dense screen.
const WORK_IMAGE_WIDTH: u32 = 1520;
const WORK_IMAGE_HEIGHT: u32 = 1280;

/// How wide a work card image is on the page, so the browser can pick a file
/// from the `srcset`. Desktop: the image panel, which is 760 px in a 1440 px
/// window and never wider. Phone: the window minus the 20 px of section
/// padding on each side.
const WORK_IMAGE_SIZES: &str = "(min-width: 64rem) 760px, calc(100vw - 2.5rem)";

/// The text of one work card.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WorkText {
    /// The role and the years.
    pub(crate) meta: Signal<String>,
    pub(crate) location: Signal<String>,
    /// The company name.
    pub(crate) title: Signal<String>,
    pub(crate) summary: Signal<String>,
    pub(crate) problem: Signal<String>,
    pub(crate) approach: Signal<String>,
    pub(crate) outcome: Signal<String>,
    pub(crate) image_alt: Signal<String>,
}

/// One "term: text" row in a work card.
#[component]
fn Fact(#[prop(into)] term: ViewFn, #[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1 lg:flex-row lg:gap-4">
            <dt class="type-label lg:w-20 lg:shrink-0">{term.run()}</dt>
            <dd class="type-small text-muted-foreground">{text}</dd>
        </div>
    }
}

/// One job in the Work deck: text on the left and an image on the right on
/// desktop, the image on top on a phone.
///
/// The image panel is one link. It opens the company's page in a new tab.
///
/// `index` and `count` place the card in the deck, which scales covered cards.
/// The card pins only in a window tall enough to show all of it (`tall`). A
/// pinned card can sit under the next card and still take keyboard focus, so a
/// card with keyboard focus moves above the others (`z-10`).
///
/// When the card scrolls into view its text rises and its image settles from
/// 104 %. Both classes sit on children: the `<li>` already has an animation of
/// its own (`deck-card`), and an element can run only one `animation` rule.
#[component]
pub(crate) fn WorkCard(
    text: WorkText,
    company: Company,
    stack: &'static [&'static str],
    image: &'static str,
    index: usize,
    count: usize,
) -> impl IntoView {
    let i18n = use_i18n();
    // The last card is never covered, so it never shrinks.
    let deck_class = if index + 1 < count { "deck-card" } else { "" };
    let tags = Signal::derive(move || stack.iter().map(ToString::to_string).collect());

    // The single grid row is exactly the card height, so the image cannot
    // stretch the row past the card's bottom edge.
    view! {
        <li
            use:reveal
            class=format!(
                "has-[a:focus-visible]:z-10 lg:top-[104px] lg:tall:motion-safe:sticky {deck_class}",
            )
            style=format!("--i: {index}; --n: {count}")
        >
            <Card class="gap-0 overflow-hidden rounded-xl py-0 shadow-none lg:grid lg:h-[640px] lg:grid-cols-[minmax(0,13fr)_minmax(0,19fr)] lg:grid-rows-[minmax(0,1fr)]">
                // `--i` on the `<li>` is the place in the deck. The children
                // set their own, which is the order of their entrance.
                <article class="rise order-2 flex flex-col gap-6 p-5 [--i:1] lg:order-1 lg:justify-between lg:gap-5 lg:p-7 xl:gap-8 xl:p-10">
                    <header class="flex flex-col gap-3 lg:gap-4">
                        <div class="flex flex-col gap-1 type-small">
                            <p class="text-primary">{text.meta}</p>
                            <p class="text-muted-foreground">{text.location}</p>
                        </div>
                        <h3 class="type-heading">{text.title}</h3>
                        <p class="type-body text-muted-foreground lg:type-lead">{text.summary}</p>
                    </header>
                    <dl class="flex flex-col gap-4 lg:gap-3">
                        <Fact term=move || t!(i18n, work.problem) text=text.problem />
                        <Fact term=move || t!(i18n, work.approach) text=text.approach />
                        <Fact term=move || t!(i18n, work.outcome) text=text.outcome />
                    </dl>
                    <TagList tags=tags />
                </article>
                // The card clips its content, so the focus outline is drawn
                // inside the panel. The image fills the panel and the panel
                // crops it: the sides in a narrow window, the top and bottom
                // on a phone. The panel also clips the image while it is
                // larger than the panel (the entrance and the pointer zoom).
                //
                // The image sits on a layer below the panel's own content
                // (`isolate` and `-z-10`). A browser paints a positioned child
                // over its parent's outline, so without this the image would
                // hide the focus outline.
                <a
                    href=company.url
                    target="_blank"
                    rel="noopener noreferrer"
                    aria-label=move || {
                        t_string!(i18n, work.open_company, company = company.name)
                    }
                    class="group relative isolate order-1 block h-60 overflow-hidden bg-muted focus-visible:-outline-offset-2 lg:order-2 lg:h-full"
                >
                    <img
                        src=image
                        srcset=work_image_srcset(image, WORK_IMAGE_WIDTH)
                        sizes=WORK_IMAGE_SIZES
                        alt=text.image_alt
                        width=WORK_IMAGE_WIDTH
                        height=WORK_IMAGE_HEIGHT
                        loading="lazy"
                        decoding="async"
                        class="zoom absolute inset-0 -z-10 size-full object-cover transition-transform duration-300 [--i:0] motion-safe:group-hover:scale-[1.02]"
                    />
                    <span class="absolute top-3 right-3 inline-flex size-9 items-center justify-center rounded-full bg-background transition-colors group-hover:bg-primary group-hover:text-primary-foreground lg:top-5 lg:right-5 lg:size-10">
                        <Icon
                            name=IconName::ArrowUpRight
                            class="size-4 transition-transform motion-safe:group-hover:translate-x-0.5 motion-safe:group-hover:-translate-y-0.5 lg:size-[18px]"
                        />
                    </span>
                </a>
            </Card>
        </li>
    }
}

/// One degree or course row in the Education section.
///
/// The school name moves a little to the right while the pointer is on the
/// row. A course row is also one link: the certificate link covers the whole
/// row. A degree row has no link.
///
/// A phone puts the date at the end of the school line, then the title, then
/// the tags. Desktop puts the four parts in one line.
///
/// When the row scrolls into view its rule grows from the left and its text
/// rises.
#[component]
pub(crate) fn EducationRow(
    #[prop(into)] date: Signal<String>,
    school: &'static str,
    logo: &'static str,
    #[prop(into)] title: Signal<String>,
    /// A line under the title: the location of the degree.
    #[prop(optional, into)]
    subtitle: Option<Signal<String>>,
    #[prop(optional)] certificate: Option<&'static str>,
    #[prop(optional, into)] tags: Signal<Vec<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let below_title = match (subtitle, certificate) {
        (Some(subtitle), _) => Some(
            view! { <p class="type-small text-muted-foreground">{subtitle}</p> }.into_any(),
        ),
        (None, Some(url)) => Some(
            view! {
                <a
                    href=url
                    target="_blank"
                    rel="noopener noreferrer"
                    // `after:` stretches the link over the row. The `<li>` is
                    // its containing block (`rule-draw` is `relative`).
                    class="group/link inline-flex w-fit items-center gap-1 type-label underline underline-offset-4 after:absolute after:inset-0"
                >
                    {t!(i18n, education.certificate)}
                    <Icon
                        name=IconName::ArrowUpRight
                        class="size-3.5 transition-transform motion-safe:group-hover/link:translate-x-0.5 motion-safe:group-hover/link:-translate-y-0.5"
                    />
                </a>
            }
                .into_any(),
        ),
        (None, None) => None,
    };

    // Phone: two columns, the school and the date, with the title and the
    // tags across both. Desktop: four columns in one row.
    view! {
        <li use:reveal class="rule-draw group">
            <div class="rise grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2.5 py-4 lg:grid-cols-[193fr_302fr_302fr_411fr] lg:items-start lg:gap-6 lg:py-5">
                <p class="col-start-2 row-start-1 type-small text-muted-foreground lg:col-start-1">
                    {date}
                </p>
                <div class="col-start-1 row-start-1 flex items-center gap-3 transition-transform duration-300 ease-out-quart lg:col-start-2 lg:gap-4 motion-safe:group-hover:translate-x-1">
                    <img
                        src=logo
                        alt=""
                        width="40"
                        height="40"
                        loading="lazy"
                        decoding="async"
                        class="size-8 shrink-0 rounded-md border lg:size-10"
                    />
                    <h4 class="type-title">{school}</h4>
                </div>
                <div class="col-span-2 flex flex-col gap-1.5 lg:col-span-1 lg:col-start-3 lg:row-start-1">
                    <p class="type-label-lg">{title}</p>
                    {below_title}
                </div>
                <TagList
                    tags=tags
                    class="col-span-2 lg:col-span-1 lg:col-start-4 lg:row-start-1"
                    tag_class="text-foreground"
                />
            </div>
        </li>
    }
}

/// One LinkedIn post in the Writing carousel. The whole card is the link.
///
/// `index` is the place in the carousel. The cards rise one after the other
/// when the carousel scrolls into view. The first three fill a desktop window,
/// so later cards do not wait longer than the third.
#[component]
pub(crate) fn PostCard(
    index: usize,
    title: &'static str,
    url: &'static str,
    cover: &'static str,
    #[prop(into)] likes: Signal<String>,
    #[prop(into)] comments: Signal<String>,
    /// Desktop shows the long month name, a phone the short one.
    #[prop(into)]
    date_long: Signal<String>,
    #[prop(into)] date_short: Signal<String>,
) -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <li class="rise w-[280px] shrink-0 snap-start lg:w-[410px]" style=format!("--i: {}", index.min(3))>
            <a
                href=url
                target="_blank"
                rel="noopener noreferrer"
                class="group flex flex-col gap-4 lg:gap-5"
            >
                <div class="relative aspect-square overflow-hidden rounded-lg bg-muted">
                    <img
                        src=cover
                        alt=""
                        width="483"
                        height="483"
                        loading="lazy"
                        decoding="async"
                        class="size-full object-cover transition-transform duration-300 motion-safe:group-hover:scale-[1.02]"
                    />
                    <span class="absolute top-4 right-4 inline-flex size-9 items-center justify-center rounded-full bg-background transition-colors group-hover:bg-primary group-hover:text-primary-foreground lg:size-10">
                        <Icon
                            name=IconName::ArrowUpRight
                            class="size-4 transition-transform motion-safe:group-hover:translate-x-0.5 motion-safe:group-hover:-translate-y-0.5 lg:size-[18px]"
                        />
                    </span>
                </div>
                <div class="flex items-center gap-4 lg:gap-5">
                    <p class="flex items-center gap-2 type-label">
                        <Icon name=IconName::ThumbsUp class="text-muted-foreground" />
                        {likes}
                        <span class="sr-only">{t!(i18n, writing.likes)}</span>
                    </p>
                    <p class="flex items-center gap-2 type-label">
                        <Icon name=IconName::MessageCircle class="text-muted-foreground" />
                        {comments}
                        <span class="sr-only">{t!(i18n, writing.comments)}</span>
                    </p>
                    <p class="flex-1 text-right type-small text-muted-foreground">
                        <span class="lg:hidden">{date_short}</span>
                        <span class="hidden lg:inline">{date_long}</span>
                    </p>
                </div>
                <h3 class="type-title">
                    {title}
                    <span class="sr-only">" (" {t!(i18n, writing.opens_linkedin)} ")"</span>
                </h3>
            </a>
        </li>
    }
}
