//! Work: one card per job, newest first. On desktop the cards form a pinned deck.

use leptos::prelude::*;

use crate::components::site::cards::{WorkCard, WorkText};
use crate::components::site::layout::Section;
use crate::components::site::reveal::reveal;
use crate::data::{
    FLOWLAB, FLOWLAB_STACK, MOSS, MOSS_STACK, REDDIT, REDDIT_STACK, SWORD, SWORD_STACK,
};
use crate::i18n::{t, t_string, use_i18n};

/// A translated string as a signal, for component props.
macro_rules! text {
    ($i18n:ident, $($key:tt)+) => {
        Signal::derive(move || t_string!($i18n, $($key)+).to_string())
    };
}

const CARDS: usize = 4;

#[component]
pub(crate) fn Work() -> impl IntoView {
    let i18n = use_i18n();

    let reddit = WorkText {
        meta: text!(i18n, work.reddit.meta),
        location: text!(i18n, work.reddit.location),
        title: text!(i18n, work.reddit.title),
        summary: text!(i18n, work.reddit.summary),
        problem: Some(text!(i18n, work.reddit.problem)),
        approach: text!(i18n, work.reddit.approach),
        outcome: text!(i18n, work.reddit.outcome),
        image_alt: text!(i18n, work.reddit.image_alt),
    };
    let sword = WorkText {
        meta: text!(i18n, work.sword.meta),
        location: text!(i18n, work.sword.location),
        title: text!(i18n, work.sword.title),
        summary: text!(i18n, work.sword.summary),
        problem: None,
        approach: text!(i18n, work.sword.approach),
        outcome: text!(i18n, work.sword.outcome),
        image_alt: text!(i18n, work.sword.image_alt),
    };
    let moss = WorkText {
        meta: text!(i18n, work.moss.meta),
        location: text!(i18n, work.moss.location),
        title: text!(i18n, work.moss.title),
        summary: text!(i18n, work.moss.summary),
        problem: Some(text!(i18n, work.moss.problem)),
        approach: text!(i18n, work.moss.approach),
        outcome: text!(i18n, work.moss.outcome),
        image_alt: text!(i18n, work.moss.image_alt),
    };
    let flowlab = WorkText {
        meta: text!(i18n, work.flowlab.meta),
        location: text!(i18n, work.flowlab.location),
        title: text!(i18n, work.flowlab.title),
        summary: text!(i18n, work.flowlab.summary),
        problem: Some(text!(i18n, work.flowlab.problem)),
        approach: text!(i18n, work.flowlab.approach),
        outcome: text!(i18n, work.flowlab.outcome),
        image_alt: text!(i18n, work.flowlab.image_alt),
    };

    view! {
        <Section id="work" labelledby="work-heading">
            <div
                use:reveal
                class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between lg:gap-12"
            >
                <h2 id="work-heading" class="rise type-display">{t!(i18n, work.heading)}</h2>
                <p class="rise type-lead text-muted-foreground [--i:1] lg:max-w-[410px]">
                    {t!(i18n, work.intro)}
                </p>
            </div>
            <ol class="deck flex flex-col gap-4 lg:gap-6">
                <WorkCard
                    text=reddit
                    company=REDDIT
                    stack=REDDIT_STACK
                    image="/images/work-reddit.webp"
                    image_width=1360
                    image_height=517
                    index=0
                    count=CARDS
                />
                <WorkCard
                    text=sword
                    company=SWORD
                    stack=SWORD_STACK
                    image="/images/work-sword.webp"
                    image_width=736
                    image_height=660
                    index=1
                    count=CARDS
                />
                <WorkCard
                    text=moss
                    company=MOSS
                    stack=MOSS_STACK
                    image="/images/work-moss.webp"
                    image_width=1360
                    image_height=830
                    index=2
                    count=CARDS
                />
                <WorkCard
                    text=flowlab
                    company=FLOWLAB
                    stack=FLOWLAB_STACK
                    image="/images/work-flowlab.webp"
                    image_width=1360
                    image_height=646
                    index=3
                    count=CARDS
                />
            </ol>
        </Section>
    }
}
