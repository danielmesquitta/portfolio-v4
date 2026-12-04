//! Contact and the footer.

use std::time::Duration;

use leptos::prelude::*;
use leptos_use::{UseClipboardReturn, use_clipboard};

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::layout::{Lines, Section};
use crate::components::site::nav::LangSwitch;
use crate::components::site::reveal::reveal;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::{EMAIL, GITHUB_URL, LINKEDIN_URL, MAILTO, RESUME_URL};
use crate::logic::today::Today;

/// How long the address gives way to "Email address copied".
const COPIED_NOTE: Duration = Duration::from_secs(2);

/// The email address as plain text, with a button that copies it.
///
/// "Send an email" is a `mailto:` link, which does nothing for a visitor with
/// no mail program set up. Here they can read the address or copy it.
///
/// After a copy, a note takes the place of the address for two seconds. Both
/// sit in one grid cell, which keeps the width of the address, so the button
/// does not move.
#[component]
fn EmailAddress() -> impl IntoView {
    let i18n = use_i18n();
    let UseClipboardReturn { copy, .. } = use_clipboard();
    let copied = RwSignal::new(false);
    let on_click = move |_| {
        copy(EMAIL);
        copied.set(true);
        set_timeout(move || copied.set(false), COPIED_NOTE);
    };

    view! {
        <div class="flex items-center gap-3">
            <p class="grid min-w-0 type-label-lg">
                <span class="col-start-1 row-start-1 break-all" class:invisible=move || copied.get()>
                    {EMAIL}
                </span>
                // `aria-live` lets a screen reader announce the note.
                <span aria-live="polite" class="col-start-1 row-start-1">
                    {move || copied.get().then_some(t_string!(i18n, quick_menu.copied))}
                </span>
            </p>
            <button
                type="button"
                aria-label=move || t_string!(i18n, quick_menu.copy_email)
                on:click=on_click
                class="inline-flex size-11 shrink-0 items-center justify-center rounded-full bg-secondary transition hover:bg-accent active:scale-[0.96]"
            >
                <Icon name=IconName::Copy class="size-[18px]" />
            </button>
        </div>
    }
}

#[component]
pub(crate) fn Contact() -> impl IntoView {
    let i18n = use_i18n();
    let line = |extra: &str| button_class(ButtonVariant::Line, ButtonSize::Pill, extra);

    view! {
        <Section id="contact" labelledby="contact-heading" class="gap-8 lg:gap-12">
            // The translation has a line break for phones. Desktop puts the
            // lines in one row, with the width of a space between them. The
            // lines rise the same way as the hero headline, so the page ends
            // the way it starts.
            <h2 use:reveal id="contact-heading" class="type-hero lg:flex lg:flex-wrap lg:gap-x-[0.2em]">
                <Lines text=Signal::derive(move || t_string!(i18n, contact.heading).to_string()) />
            </h2>
            <div
                use:reveal
                class="flex flex-col gap-8 lg:flex-row lg:items-end lg:justify-between lg:gap-12"
            >
                <div class="rise flex flex-col gap-5 lg:max-w-[560px]">
                    <p class="type-lead text-muted-foreground">{t!(i18n, contact.text)}</p>
                    <EmailAddress />
                </div>
                <div class="rise flex flex-col gap-3 [--i:1] lg:flex-row lg:items-center">
                    <a
                        href=MAILTO
                        class=button_class(ButtonVariant::Default, ButtonSize::Pill, "w-full lg:w-auto")
                    >
                        {t!(i18n, contact.email)}
                    </a>
                    <div class="flex gap-2 lg:gap-3">
                        <a
                            href=LINKEDIN_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            class=line("flex-1 px-3 lg:flex-none lg:px-6")
                        >
                            "LinkedIn"
                        </a>
                        <a
                            href=GITHUB_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            class=line("flex-1 px-3 lg:flex-none lg:px-6")
                        >
                            "GitHub"
                        </a>
                        <a
                            href=RESUME_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            class=line("flex-1 px-3 lg:flex-none lg:px-6")
                        >
                            {t!(i18n, hero.resume)}
                        </a>
                    </div>
                </div>
            </div>
        </Section>
    }
}

/// The footer: a rule, the name as a full-width wordmark, and a line of links.
#[component]
pub(crate) fn Footer() -> impl IntoView {
    let i18n = use_i18n();
    let year = expect_context::<Today>().year;

    view! {
        // The 96 px at the bottom keep the last row above the fixed Ask AI
        // button on desktop and above the navigation pill on a phone. Both
        // would cover the language links.
        <footer class="mx-auto flex w-full max-w-[1440px] flex-col gap-8 px-5 pt-10 pb-24 lg:gap-10 lg:px-20">
            <hr class="border-t" />
            // The name rises from behind the bottom edge of its box.
            <p use:reveal aria-hidden="true" class="type-wordmark lg:whitespace-nowrap">
                <span class="line">
                    <span class="line-inner">"Daniel Mesquita"</span>
                </span>
            </p>
            <div class="flex flex-col gap-8 lg:flex-row lg:items-center lg:justify-between lg:gap-6">
                <div class="order-first flex items-center gap-6 type-label lg:order-last">
                    <a
                        href=GITHUB_URL
                        target="_blank"
                        rel="noopener noreferrer"
                        class="link-grow tap-area"
                    >
                        "GitHub"
                    </a>
                    <a
                        href=LINKEDIN_URL
                        target="_blank"
                        rel="noopener noreferrer"
                        class="link-grow tap-area"
                    >
                        "LinkedIn"
                    </a>
                    <LangSwitch class="gap-6" />
                </div>
                // On desktop these two lines join the row; on a phone they stack.
                <div class="flex flex-col gap-1 type-small text-muted-foreground lg:contents">
                    <p>{t!(i18n, footer.copyright, year = year)}</p>
                    <p>{t!(i18n, footer.built_with)}</p>
                </div>
            </div>
        </footer>
    }
}
