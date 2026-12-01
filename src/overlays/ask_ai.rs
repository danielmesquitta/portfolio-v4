//! Ask AI: a chat panel. It slides in from the right on desktop and covers the
//! screen on a phone.

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::ask::{MAX_QUESTION_CHARS, ask};
use crate::components::site::button::{ButtonSize, ButtonVariant, button_class};
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::ui::separator::Separator;
use crate::i18n::{t, t_string, td_string, use_i18n};

/// Who wrote a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Author {
    Visitor,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    author: Author,
    text: String,
}

/// The note, the suggested questions, and the conversation.
#[component]
fn Conversation(
    messages: RwSignal<Vec<Message>>,
    pending: RwSignal<bool>,
    send: Callback<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let suggestion = move |text: Signal<String>| {
        view! {
            <button
                type="button"
                on:click=move |_| send.run(text.get_untracked())
                class=button_class(ButtonVariant::Line, ButtonSize::PillSm, "w-fit")
            >
                {text}
            </button>
        }
    };

    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-6">
            <p class="type-small text-muted-foreground">{t!(i18n, ask_ai.note)}</p>
            <div class="flex flex-col items-start gap-2">
                {suggestion(Signal::derive(move || t_string!(i18n, ask_ai.suggestion_languages).to_string()))}
                {suggestion(Signal::derive(move || t_string!(i18n, ask_ai.suggestion_releases).to_string()))}
            </div>
            <ol role="log" aria-live="polite" class="flex flex-col gap-4">
                <For
                    each=move || messages.get().into_iter().enumerate()
                    key=|(index, _)| *index
                    children=move |(_, message)| {
                        let (row, bubble) = match message.author {
                            Author::Visitor => ("justify-end", "bg-primary text-primary-foreground"),
                            Author::Assistant => ("justify-start", "bg-secondary text-secondary-foreground"),
                        };
                        view! {
                            <li class=format!("flex {row}")>
                                <p class=format!(
                                    "max-w-[300px] rounded-xl px-4 py-3 type-small {bubble}"
                                )>{message.text}</p>
                            </li>
                        }
                    }
                />
                <Show when=move || pending.get()>
                    <li class="flex justify-start">
                        <p class="rounded-xl bg-secondary px-4 py-3 type-small text-muted-foreground">
                            {t!(i18n, ask_ai.thinking)}
                        </p>
                    </li>
                </Show>
            </ol>
        </div>
    }
}

/// The question field and the Send button.
#[component]
fn Composer(
    draft: RwSignal<String>,
    pending: RwSignal<bool>,
    send: Callback<String>,
) -> impl IntoView {
    let i18n = use_i18n();
    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        send.run(draft.get_untracked());
    };

    view! {
        <form on:submit=on_submit class="flex shrink-0 items-center gap-3 p-6">
            <input
                type="text"
                autocomplete="off"
                maxlength=MAX_QUESTION_CHARS.to_string()
                aria-label=move || t_string!(i18n, ask_ai.placeholder)
                placeholder=move || t_string!(i18n, ask_ai.placeholder)
                prop:value=draft
                on:input=move |event| draft.set(event_target_value(&event))
                class="h-11 min-w-0 flex-1 rounded-lg border border-input bg-card px-4 type-body outline-none placeholder:text-muted-foreground focus-visible:border-ring"
            />
            <button
                type="submit"
                disabled=move || pending.get()
                class=button_class(ButtonVariant::Default, ButtonSize::PillSm, "")
            >
                {t!(i18n, ask_ai.send)}
            </button>
        </form>
    }
}

#[component]
pub(crate) fn AskAi() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let messages = RwSignal::new(Vec::<Message>::new());
    let draft = RwSignal::new(String::new());
    let pending = RwSignal::new(false);

    let reply = move |text: String| {
        messages.update(|all| {
            all.push(Message {
                author: Author::Assistant,
                text,
            });
        });
    };

    let send = Callback::new(move |question: String| {
        let question = question.trim().to_string();
        if question.is_empty() || pending.get_untracked() {
            return;
        }
        draft.set(String::new());
        let locale = i18n.get_locale_untracked();
        let too_long = question.chars().count() > MAX_QUESTION_CHARS;
        messages.update(|all| {
            all.push(Message {
                author: Author::Visitor,
                text: question.clone(),
            });
        });
        if too_long {
            reply(td_string!(locale, ask_ai.too_long).to_string());
            return;
        }
        pending.set(true);
        spawn_local(async move {
            let text = ask(question, locale)
                .await
                .unwrap_or_else(|_| td_string!(locale, ask_ai.error).to_string());
            reply(text);
            pending.set(false);
        });
    });

    view! {
        <Modal
            overlay=Overlay::AskAi
            label=move || t_string!(i18n, ask_ai.title)
            class="overlay-side m-0 h-dvh w-full lg:ml-auto lg:w-[420px]"
        >
            <div class="flex h-full flex-col bg-popover lg:border-l">
                <div class="flex shrink-0 items-center gap-4 p-6">
                    <h2 class="flex-1 type-label-lg">{t!(i18n, ask_ai.title)}</h2>
                    <button
                        type="button"
                        aria-label=move || t_string!(i18n, ask_ai.close)
                        on:click=move |_| overlay.close()
                        class="text-muted-foreground transition-colors hover:text-foreground"
                    >
                        <Icon name=IconName::X class="size-5" />
                    </button>
                </div>
                <Separator />
                <Conversation messages pending send />
                <Composer draft pending send />
            </div>
        </Modal>
    }
}
