//! The full-screen phone menu. Its controls sit at the bottom, like the
//! navigation pill that opens it.

use leptos::prelude::*;

use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::layout::section_link_rel;
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::site::nav::{LangLabel, LangSwitch};
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::RESUME_URL;
use crate::logic::locale::section_href;

/// A big section link. It closes the menu. Then the router scrolls to the
/// section, or the browser loads the home page at that section (see
/// `section_link_rel`).
#[component]
fn MenuLink(id: &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    view! {
        <li>
            <a
                href=move || section_href(i18n.get_locale(), id)
                rel=section_link_rel()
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
            // The links sit at the bottom, where a thumb reaches them.
            // `mt-auto` pushes them down and still lets a short window scroll
            // up to the first link, which `justify-end` would cut off.
            <div class="flex h-full flex-col gap-12 overflow-y-auto bg-background p-5">
                <nav aria-label=move || t_string!(i18n, nav.label) class="mt-auto">
                    <ul class="flex flex-col gap-5">
                        // The same order as the sections on the page.
                        <MenuLink id="about">{t!(i18n, nav.about)}</MenuLink>
                        <MenuLink id="work">{t!(i18n, nav.work)}</MenuLink>
                        <MenuLink id="education">{t!(i18n, nav.education)}</MenuLink>
                        <MenuLink id="writing">{t!(i18n, nav.writing)}</MenuLink>
                        <MenuLink id="contact">{t!(i18n, nav.contact)}</MenuLink>
                    </ul>
                </nav>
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
                    // The same pill as the navigation, in the same place, so
                    // the close button is where the menu button was.
                    <div class="flex h-14 shrink-0 items-center justify-between rounded-full border bg-card pr-1.5 pl-6">
                        <a
                            href=move || section_href(i18n.get_locale(), "top")
                            rel=section_link_rel()
                            on:click=move |_| overlay.close()
                            class="tap-area type-label-lg"
                        >
                            "danielmesquitta"
                        </a>
                        <button
                            type="button"
                            aria-label=move || t_string!(i18n, nav.close_menu)
                            on:click=move |_| overlay.close()
                            class="inline-flex size-11 items-center justify-center rounded-full bg-secondary transition active:scale-[0.96]"
                        >
                            <Icon name=IconName::X class="size-[18px]" />
                        </button>
                    </div>
                </div>
            </div>
        </Modal>
    }
}
