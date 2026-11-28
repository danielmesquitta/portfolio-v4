//! What I believe: the statement and four numbers.

use leptos::prelude::*;

use crate::components::site::count_up::CountUp;
use crate::components::site::layout::{Section, SectionLabel};
use crate::i18n::{t, t_string, use_i18n};

/// Whether a number uses the accent color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tone {
    #[default]
    Plain,
    Accent,
}

/// A big number over a short line, with a rule above.
#[component]
fn StatNumber(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] tone: Tone,
) -> impl IntoView {
    let tone_class = match tone {
        Tone::Plain => "",
        Tone::Accent => "text-primary",
    };
    view! {
        <li class="flex flex-col gap-3 border-t pt-3 lg:gap-4 lg:pt-4">
            <p class=format!("type-stat {tone_class}")>
                <CountUp value=value />
            </p>
            <p class="type-body text-muted-foreground lg:max-w-[260px]">{label}</p>
        </li>
    }
}

#[component]
pub(crate) fn Belief() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <Section labelledby="belief-heading">
            <div class="flex flex-col gap-6 lg:gap-8">
                <SectionLabel>{t!(i18n, belief.label)}</SectionLabel>
                // The line break is for desktop only. A phone wraps the line.
                <h2 id="belief-heading" class="type-display lg:max-w-[960px] lg:whitespace-pre-line">
                    {t!(i18n, belief.statement)}
                </h2>
                <p class="type-lead text-muted-foreground lg:max-w-[520px]">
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
                />
                <StatNumber
                    value=move || t_string!(i18n, belief.cost_value)
                    label=move || t_string!(i18n, belief.cost_label)
                />
                <StatNumber
                    value=move || t_string!(i18n, belief.requests_value)
                    label=move || t_string!(i18n, belief.requests_label)
                />
            </ul>
        </Section>
    }
}
