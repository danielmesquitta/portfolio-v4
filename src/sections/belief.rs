//! What I believe: the statement and four numbers.

use leptos::prelude::*;

use crate::components::site::count_up::CountUp;
use crate::components::site::layout::{Section, SectionLabel};
use crate::components::site::reveal::reveal;
use crate::i18n::{t, t_string, use_i18n};

/// Whether a number uses the accent color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tone {
    #[default]
    Plain,
    Accent,
}

/// A big number over a short line, with a rule above.
///
/// When it scrolls into view the rule grows from the left and the text rises.
/// `class` sets the place in the desktop row (`lg:[--i:1]`), which delays the
/// entrance, so the four numbers enter from left to right.
///
/// The item is a size container (`@container`): `type-stat` reads its width to
/// keep the number on one row in every language.
#[component]
fn StatNumber(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] tone: Tone,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let tone_class = match tone {
        Tone::Plain => "",
        Tone::Accent => "text-primary",
    };
    view! {
        <li use:reveal class=format!("rule-draw @container flex flex-col gap-3 pt-3 lg:gap-4 lg:pt-4 {class}")>
            <p class=format!("rise type-stat {tone_class}")>
                <CountUp value=value />
            </p>
            <p class="rise type-body text-muted-foreground lg:max-w-[260px]">{label}</p>
        </li>
    }
}

#[component]
pub(crate) fn Belief() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section labelledby="belief-heading">
            <div use:reveal class="flex flex-col gap-6 lg:gap-8">
                <SectionLabel class="rise">{t!(i18n, belief.label)}</SectionLabel>
                // The line break is for desktop only. A phone wraps the line.
                <h2
                    id="belief-heading"
                    class="rise type-display [--i:1] lg:max-w-[960px] lg:whitespace-pre-line"
                >
                    {t!(i18n, belief.statement)}
                </h2>
                <p class="rise type-lead text-muted-foreground [--i:2] lg:max-w-[520px]">
                    {t!(i18n, belief.method)}
                </p>
            </div>
            <ul class="grid gap-8 lg:grid-cols-4 lg:gap-6">
                <StatNumber
                    value=move || t_string!(i18n, belief.latency_value)
                    label=move || t_string!(i18n, belief.latency_label)
                />
                <StatNumber
                    value=move || t_string!(i18n, belief.savings_value)
                    label=move || t_string!(i18n, belief.savings_label)
                    tone=Tone::Accent
                    class="lg:[--i:1]"
                />
                <StatNumber
                    value=move || t_string!(i18n, belief.cost_value)
                    label=move || t_string!(i18n, belief.cost_label)
                    class="lg:[--i:2]"
                />
                <StatNumber
                    value=move || t_string!(i18n, belief.users_value)
                    label=move || t_string!(i18n, belief.users_label)
                    class="lg:[--i:3]"
                />
            </ul>
        </Section>
    }
}
