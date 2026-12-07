//! Quick menu (⌘K / Ctrl+K): search the page sections and the site actions.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos_use::{UseClipboardReturn, use_clipboard};
use std::time::Duration;

use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::site::terminal_window::PageTerminal;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::separator::Separator;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::{EMAIL, RESUME_URL};
use crate::logic::locale::{section_href, switch_locale};
use crate::logic::quick_menu::items::{Action, Group, Item, filter, items};

/// The search field. Arrow keys move through the results; `Enter` runs one.
#[component]
fn SearchField(
    query: RwSignal<String>,
    active: RwSignal<usize>,
    results: Memo<Vec<Item>>,
    input: NodeRef<html::Input>,
    run: Callback<Action>,
) -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();

    let on_keydown = move |event: ev::KeyboardEvent| {
        let count = results.with_untracked(Vec::len);
        match event.key().as_str() {
            "ArrowDown" if count > 0 => {
                event.prevent_default();
                active.update(|i| *i = (*i + 1) % count);
            }
            "ArrowUp" if count > 0 => {
                event.prevent_default();
                active.update(|i| *i = (*i + count - 1) % count);
            }
            "Enter" => {
                event.prevent_default();
                let item =
                    results.with_untracked(|items| items.get(active.get_untracked()).copied());
                if let Some(item) = item {
                    run.run(item.action);
                }
            }
            _ => {}
        }
    };

    view! {
        <div class="flex h-15 shrink-0 items-center gap-3 px-5">
            <Icon name=IconName::Search class="size-[18px] text-muted-foreground" />
            <input
                node_ref=input
                type="text"
                role="combobox"
                autofocus=true
                autocomplete="off"
                spellcheck="false"
                aria-expanded="true"
                aria-controls="quick-menu-list"
                aria-activedescendant=move || format!("quick-menu-item-{}", active.get())
                aria-label=move || t_string!(i18n, quick_menu.placeholder)
                placeholder=move || t_string!(i18n, quick_menu.placeholder)
                prop:value=query
                on:input=move |event| {
                    query.set(event_target_value(&event));
                    active.set(0);
                }
                on:keydown=on_keydown
                class="min-w-0 flex-1 bg-transparent type-body outline-none placeholder:text-muted-foreground"
            />
            <button
                type="button"
                aria-label=move || t_string!(i18n, quick_menu.hint_close)
                on:click=move |_| overlay.close()
            >
                <Kbd>"esc"</Kbd>
            </button>
        </div>
    }
}

/// The results, grouped under "Go to" and "Actions", or the empty state.
#[component]
fn ResultList(
    query: RwSignal<String>,
    active: RwSignal<usize>,
    results: Memo<Vec<Item>>,
    copied: RwSignal<bool>,
    run: Callback<Action>,
) -> impl IntoView {
    let i18n = use_i18n();

    move || {
        let items = results.get();
        if items.is_empty() {
            return view! {
                <div class="flex flex-col gap-1 px-3 py-8">
                    <p class="type-body">
                        {t_string!(i18n, quick_menu.no_result, query = query.get())}
                    </p>
                    <p class="type-small text-muted-foreground">
                        {t!(i18n, quick_menu.no_result_hint)}
                    </p>
                </div>
            }
            .into_any();
        }
        let mut previous_group = None;
        let rows = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let heading = (previous_group != Some(item.group)).then(|| {
                    let label = match item.group {
                        Group::GoTo => t_string!(i18n, quick_menu.go_to),
                        Group::Actions => t_string!(i18n, quick_menu.actions),
                    };
                    view! {
                        <li role="presentation" class="px-3 py-2 type-caption text-muted-foreground">
                            {label}
                        </li>
                    }
                });
                previous_group = Some(item.group);
                let label = if item.action == Action::CopyEmail && copied.get() {
                    t_string!(i18n, quick_menu.copied)
                } else {
                    item.label
                };
                view! {
                    {heading}
                    <li
                        id=format!("quick-menu-item-{index}")
                        role="option"
                        aria-selected=move || (active.get() == index).to_string()
                        on:mousemove=move |_| active.set(index)
                        on:click=move |_| run.run(item.action)
                        class="flex h-11 cursor-pointer items-center gap-3 rounded-md px-3 type-body aria-selected:bg-accent"
                    >
                        <Icon name=item.icon class="size-[18px] text-muted-foreground" />
                        <span>{label}</span>
                    </li>
                }
            })
            .collect_view();
        view! {
            <ul id="quick-menu-list" role="listbox" class="flex flex-col gap-1">
                {rows}
            </ul>
        }
        .into_any()
    }
}

/// The keyboard hints at the bottom. Desktop only: a phone has no arrow keys.
#[component]
fn Hints() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="hidden h-11 shrink-0 items-center gap-5 px-5 type-caption text-muted-foreground lg:flex">
            <span class="flex items-center gap-2">
                <Kbd>"↑↓"</Kbd>
                {t!(i18n, quick_menu.hint_move)}
            </span>
            <span class="flex items-center gap-2">
                <Kbd>"↵"</Kbd>
                {t!(i18n, quick_menu.hint_open)}
            </span>
            <span class="flex items-center gap-2">
                <Kbd>"esc"</Kbd>
                {t!(i18n, quick_menu.hint_close)}
            </span>
        </div>
    }
}

#[component]
pub(crate) fn QuickMenu() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let UseClipboardReturn { copy, .. } = use_clipboard();
    // Read here, not in `run`: a click handler has no context.
    let page_terminal = use_context::<PageTerminal>();

    let query = RwSignal::new(String::new());
    let active = RwSignal::new(0_usize);
    let copied = RwSignal::new(false);
    let input = NodeRef::<html::Input>::new();
    let results = Memo::new(move |_| filter(&items(i18n.get_locale()), &query.get()));

    // Start fresh each time the menu opens.
    Effect::new(move |_| {
        if overlay.is_open(Overlay::QuickMenu) {
            query.set(String::new());
            active.set(0);
            copied.set(false);
            if let Some(input) = input.get_untracked() {
                let _ = input.focus();
            }
        }
    });

    let run = Callback::new(move |action: Action| match action {
        Action::GoTo(id) => {
            overlay.close();
            // On the home page this only changes the #fragment, so the browser
            // scrolls. On the 404 page it loads the home page.
            let _ = window()
                .location()
                .set_href(&section_href(i18n.get_locale_untracked(), id));
        }
        Action::CopyEmail => {
            copy(EMAIL);
            copied.set(true);
            set_timeout(
                move || {
                    if overlay.0.get_untracked() == Some(Overlay::QuickMenu) {
                        overlay.close();
                    }
                },
                Duration::from_millis(900),
            );
        }
        Action::OpenResume => {
            overlay.close();
            // Runs inside a click or key press, so browsers allow the new tab.
            let _ = window().open_with_url_and_target(RESUME_URL, "_blank");
        }
        // A page with a terminal of its own shows that one again.
        Action::OpenTerminal => match page_terminal {
            Some(terminal) => {
                overlay.close();
                terminal.reopen();
            }
            None => overlay.open(Overlay::Terminal),
        },
        Action::AskAi => overlay.open(Overlay::AskAi),
        Action::SwitchTo(locale) => {
            overlay.close();
            switch_locale(i18n, locale);
        }
    });

    view! {
        <Modal
            overlay=Overlay::QuickMenu
            label=move || t_string!(i18n, quick_menu.title)
            class="w-[min(640px,calc(100vw-2.5rem))]"
        >
            <div class="flex max-h-[min(768px,calc(100dvh-4rem))] flex-col overflow-hidden rounded-xl border bg-popover">
                <SearchField query active results input run />
                <Separator />
                <div class="min-h-0 flex-1 overflow-y-auto p-3">
                    <ResultList query active results copied run />
                </div>
                <Separator />
                <Hints />
            </div>
        </Modal>
    }
}
