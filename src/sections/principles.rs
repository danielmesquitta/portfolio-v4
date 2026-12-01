//! How I think: three principles.

use leptos::prelude::*;

use crate::components::site::layout::{Section, SectionLabel};
use crate::i18n::{t, use_i18n};

/// One principle: a rule, a short title, and two sentences.
#[component]
fn Principle(#[prop(into)] title: ViewFn, #[prop(into)] text: ViewFn) -> impl IntoView {
    view! {
        <li class="flex flex-col gap-4 border-t pt-4 lg:gap-6 lg:pt-6">
            <h3 class="type-heading">{title.run()}</h3>
            <p class="type-body text-muted-foreground lg:max-w-[360px]">{text.run()}</p>
        </li>
    }
}

#[component]
pub(crate) fn Principles() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section labelledby="principles-heading">
            <SectionLabel id="principles-heading">{t!(i18n, principles.label)}</SectionLabel>
            <ul class="grid gap-10 lg:grid-cols-3 lg:items-start lg:gap-6">
                <Principle
                    title=move || t!(i18n, principles.measure_title)
                    text=move || t!(i18n, principles.measure_text)
                />
                <Principle
                    title=move || t!(i18n, principles.release_title)
                    text=move || t!(i18n, principles.release_text)
                />
                <Principle
                    title=move || t!(i18n, principles.write_title)
                    text=move || t!(i18n, principles.write_text)
                />
            </ul>
        </Section>
    }
}
