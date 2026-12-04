//! How I think: three principles.

use leptos::prelude::*;

use crate::components::site::layout::{Section, SectionLabel};
use crate::components::site::reveal::reveal;
use crate::i18n::{t, use_i18n};

/// One principle: a rule, a short title, and two sentences.
///
/// When it scrolls into view the rule grows from the left and the text rises.
/// `class` sets the place in the desktop row (`lg:[--i:1]`), which delays the
/// entrance.
#[component]
fn Principle(
    #[prop(into)] title: ViewFn,
    #[prop(into)] text: ViewFn,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    view! {
        <li use:reveal class=format!("rule-draw flex flex-col gap-4 pt-4 lg:gap-6 lg:pt-6 {class}")>
            <h3 class="rise type-heading">{title.run()}</h3>
            <p class="rise type-body text-muted-foreground lg:max-w-[360px]">{text.run()}</p>
        </li>
    }
}

#[component]
pub(crate) fn Principles() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section labelledby="principles-heading">
            <div use:reveal>
                <SectionLabel id="principles-heading" class="rise">
                    {t!(i18n, principles.label)}
                </SectionLabel>
            </div>
            <ul class="grid gap-10 lg:grid-cols-3 lg:items-start lg:gap-6">
                <Principle
                    title=move || t!(i18n, principles.measure_title)
                    text=move || t!(i18n, principles.measure_text)
                />
                <Principle
                    title=move || t!(i18n, principles.release_title)
                    text=move || t!(i18n, principles.release_text)
                    class="lg:[--i:1]"
                />
                <Principle
                    title=move || t!(i18n, principles.write_title)
                    text=move || t!(i18n, principles.write_text)
                    class="lg:[--i:2]"
                />
            </ul>
        </Section>
    }
}
