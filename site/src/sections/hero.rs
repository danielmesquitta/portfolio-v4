//! Hero: the headline, the tagline, the main links, and the Python vs Go chart.

use leptos::prelude::*;

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::layout::{Lines, Section};
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::{GITHUB_URL, LINKEDIN_URL, RESUME_URL};
use crate::logic::locale::section_href;
use crate::logic::today::Today;

/// Requests per second per core, before and after the rewrite.
const PYTHON_RPS: u32 = 11;
const GO_RPS: u32 = 160;

#[component]
pub(crate) fn Hero() -> impl IntoView {
    let i18n = use_i18n();
    let years = expect_context::<Today>().years_of_experience();

    view! {
        // The first 128 px on desktop leave room for the fixed navigation
        // pill. A phone has the pill at the bottom, so 40 px are enough.
        <Section
            id="top"
            labelledby="hero-heading"
            class="gap-8 pt-10 pb-5 lg:gap-12 lg:pt-32 lg:pb-6"
        >
            // The entrance runs on CSS alone, at page load: the headline lines
            // rise, then `--i` orders the rest (`intro` in style/tailwind.css).
            <h1 id="hero-heading" class="intro-lines type-hero">
                <Lines text=Signal::derive(move || t_string!(i18n, hero.headline).to_string()) />
            </h1>
            <div class="flex flex-col gap-8 lg:flex-row lg:items-end lg:justify-between lg:gap-12">
                <p class="intro type-lead text-muted-foreground [--i:2] lg:max-w-[560px]">
                    {t!(i18n, hero.tagline, years = years)}
                </p>
                <div class="intro flex gap-3 [--i:3]">
                    <a
                        href=move || section_href(i18n.get_locale(), "work")
                        class=button_class(ButtonVariant::Default, ButtonSize::Pill, "flex-1 lg:flex-none")
                    >
                        {t!(i18n, hero.see_work)}
                    </a>
                    <a
                        href=RESUME_URL
                        target="_blank"
                        rel="noopener noreferrer"
                        class=button_class(ButtonVariant::Line, ButtonSize::Pill, "flex-1 lg:flex-none")
                    >
                        {t!(i18n, hero.resume)}
                    </a>
                    <a
                        href=GITHUB_URL
                        target="_blank"
                        rel="noopener noreferrer"
                        class=button_class(ButtonVariant::Plain, ButtonSize::Pill, "hidden lg:inline-flex")
                    >
                        "GitHub"
                    </a>
                    <a
                        href=LINKEDIN_URL
                        target="_blank"
                        rel="noopener noreferrer"
                        class=button_class(ButtonVariant::Plain, ButtonSize::Pill, "hidden lg:inline-flex")
                    >
                        "LinkedIn"
                    </a>
                </div>
            </div>
            <RpsChart />
        </Section>
    }
}

/// A number that counts up in CSS, in step with its bar. Screen readers get
/// the plain number; the counter is hidden from them.
#[component]
fn CssCount(to: u32, delay_ms: u32) -> impl IntoView {
    view! {
        <span class="tabular-nums">
            <span class="sr-only">{to}</span>
            <span
                aria-hidden="true"
                class="css-count"
                style=format!("--to: {to}; --delay: {delay_ms}ms")
            ></span>
        </span>
    }
}

/// The two bars: Python first, then Go, which grows to full width.
///
/// Desktop puts each bar in a row after the language name. A phone puts the
/// name and the number on one line and the bar under them.
#[component]
fn RpsChart() -> impl IntoView {
    let i18n = use_i18n();
    let python_share = f64::from(PYTHON_RPS) / f64::from(GO_RPS) * 100.0;

    view! {
        <figure class="intro flex flex-col gap-4 [--i:4] lg:gap-3">
            <div class="grid grid-cols-[auto_1fr] items-end gap-x-3 gap-y-2 lg:flex lg:items-center lg:gap-6">
                <span class="type-title text-muted-foreground lg:w-[193px] lg:shrink-0">"Python"</span>
                <span class="justify-self-end type-small text-muted-foreground lg:order-last lg:type-label-lg">
                    <CssCount to=PYTHON_RPS delay_ms=0 />
                    " "
                    {t!(i18n, hero.rps)}
                </span>
                // On desktop the bar track is the row minus the name and the gap.
                <span
                    aria-hidden="true"
                    class="bar-grow col-span-2 h-10 w-[var(--share)] bg-input lg:h-14 lg:w-[calc((100%-217px)*var(--share-ratio))]"
                    style=format!("--share: {python_share:.3}%; --share-ratio: {:.5}", python_share / 100.0)
                ></span>
            </div>
            <div class="grid grid-cols-[auto_1fr] items-end gap-x-3 gap-y-2 lg:flex lg:items-center lg:gap-6">
                <span class="type-title lg:w-[193px] lg:shrink-0">"Go"</span>
                <span class="justify-self-end type-small lg:hidden">
                    <CssCount to=GO_RPS delay_ms=300 />
                    " "
                    {t!(i18n, hero.rps)}
                </span>
                <span
                    class="bar-grow col-span-2 flex h-10 items-center justify-end bg-primary px-5 text-primary-foreground lg:h-14 lg:flex-1"
                    style="--delay: 300ms"
                >
                    <span class="hidden type-label-lg lg:inline">
                        <CssCount to=GO_RPS delay_ms=300 />
                        " "
                        {t!(i18n, hero.rps)}
                    </span>
                </span>
            </div>
            <figcaption class="type-small text-muted-foreground lg:pl-[217px]">
                {t!(i18n, hero.caption)}
            </figcaption>
        </figure>
    }
}
