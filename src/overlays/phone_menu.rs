//! The full-screen phone menu.

use leptos::prelude::*;

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::site::nav::{LangLabel, LangSwitch};
use crate::data::RESUME_URL;
use crate::i18n::{t, t_string, use_i18n};
use crate::locale::section_href;

/// A big section link. It closes the menu, then the router scrolls to the section.
#[component]
fn MenuLink(id: &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    view! {
        <li>
            <a
                href=move || section_href(i18n.get_locale(), id)
                on:click=move |_| overlay.close()
                class="type-heading"
            >
                {children()}
            </a>
        </li>
    }
}

#[component]
pub(crate) fn PhoneMenu() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();

    view! {
        <Modal
            overlay=Overlay::PhoneMenu
            label=move || t_string!(i18n, nav.label)
            class="overlay-full m-0 h-dvh w-full"
        >
            <div class="flex h-full flex-col justify-between bg-background p-5">
                <div class="flex flex-col gap-12">
                    <div class="flex h-14 items-center justify-between">
                        <a
                            href=move || section_href(i18n.get_locale(), "top")
                            on:click=move |_| overlay.close()
                            class="type-label-lg"
                        >
                            "danielmesquitta"
                        </a>
                        <button
                            type="button"
                            aria-label=move || t_string!(i18n, nav.close_menu)
                            on:click=move |_| overlay.close()
                            class="inline-flex size-9 items-center justify-center rounded-full bg-secondary"
                        >
                            <Icon name=IconName::X class="size-[18px]" />
                        </button>
                    </div>
                    <nav aria-label=move || t_string!(i18n, nav.label)>
                        <ul class="flex flex-col gap-5">
                            // The same order as the sections on the page.
                            <MenuLink id="about">{t!(i18n, nav.about)}</MenuLink>
                            <MenuLink id="work">{t!(i18n, nav.work)}</MenuLink>
                            <MenuLink id="education">{t!(i18n, nav.education)}</MenuLink>
                            <MenuLink id="writing">{t!(i18n, nav.writing)}</MenuLink>
                            <MenuLink id="contact">{t!(i18n, nav.contact)}</MenuLink>
                        </ul>
                    </nav>
                </div>
                <div class="flex flex-col gap-6">
                    <LangSwitch label=LangLabel::Name class="gap-4 type-label-lg" />
                    <div class="flex gap-3">
                        <button
                            type="button"
                            on:click=move |_| overlay.open(Overlay::AskAi)
                            class=button_class(ButtonVariant::Default, ButtonSize::Pill, "flex-1")
                        >
                            {t!(i18n, quick_menu.ask_ai)}
                        </button>
                        <a
                            href=RESUME_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            class=button_class(ButtonVariant::Line, ButtonSize::Pill, "flex-1")
                        >
                            {t!(i18n, hero.resume)}
                        </a>
                    </div>
                </div>
            </div>
        </Modal>
    }
}
