//! Ask AI: a chat panel and the desktop button that opens it. The panel slides
//! in from the right on desktop, 520 px wide, and covers the screen on a phone.
//! The button stays at the bottom right of a desktop window. A phone has its
//! Ask AI button in the navigation pill (`NavPill`).

use futures::StreamExt;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::site::button::{ButtonSize, ButtonVariant, ROUND_SUBMIT, button_class};
use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::ui::separator::Separator;
use crate::i18n::{t, t_string, td_string, use_i18n};
use crate::logic::ask::{
    MAX_ANSWER_CHARS, MAX_QUESTION_CHARS, MAX_TURNS, Role, Turn, ask, language,
};

/// Whether the model sees a message when the visitor asks the next question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Memory {
    /// Part of the conversation that goes to the server.
    Kept,
    /// Shown in the panel only: a question that was too long to send, or a
    /// note from the panel itself.
    PanelOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Message {
    role: Role,
    /// A signal, because an answer grows while it streams in. The list is
    /// keyed by position, so a plain string would never update on screen.
    text: RwSignal<String>,
    memory: Memory,
}

/// The conversation to send with a new question: the last [`MAX_TURNS`]
/// messages that the model should see, oldest first.
fn history(messages: &[Message]) -> Vec<Turn> {
    let turns: Vec<Turn> = messages
        .iter()
        .filter(|message| message.memory == Memory::Kept)
        .map(|message| Turn {
            role: message.role,
            // The Worker refuses a longer answer. No real answer is this long.
            text: message
                .text
                .get_untracked()
                .chars()
                .take(MAX_ANSWER_CHARS)
                .collect(),
        })
        .collect();
    let older = turns.len().saturating_sub(MAX_TURNS);
    turns.into_iter().skip(older).collect()
}

/// The note, the suggested questions, and the conversation.
#[component]
fn Conversation(
    messages: RwSignal<Vec<Message>>,
    /// True while the model has not written its first word.
    thinking: RwSignal<bool>,
    /// True from a question until the end of its answer.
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

    // Keep the newest text in view while an answer streams in.
    let scroller = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(last) = messages.get().last() {
            last.text.track();
        }
        thinking.track();
        if let Some(scroller) = scroller.get() {
            scroller.set_scroll_top(scroller.scroll_height());
        }
    });

    view! {
        <div node_ref=scroller class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-6">
            <p class="type-small text-muted-foreground">{t!(i18n, ask_ai.note)}</p>
            <div class="flex flex-col items-start gap-2">
                {suggestion(Signal::derive(move || t_string!(i18n, ask_ai.suggestion_languages).to_string()))}
                {suggestion(Signal::derive(move || t_string!(i18n, ask_ai.suggestion_releases).to_string()))}
            </div>
            // `aria-busy` asks a screen reader to wait for the full answer
            // instead of reading every piece as it arrives.
            <ol
                role="log"
                aria-live="polite"
                aria-busy=move || pending.get().to_string()
                class="flex flex-col gap-4"
            >
                <For
                    each=move || messages.get().into_iter().enumerate()
                    key=|(index, _)| *index
                    children=move |(_, message)| {
                        let (row, bubble) = match message.role {
                            Role::Visitor => ("justify-end", "bg-primary text-primary-foreground"),
                            Role::Assistant => ("justify-start", "bg-secondary text-secondary-foreground"),
                        };
                        view! {
                            <li class=format!("msg-in flex {row}")>
                                <p class=format!(
                                    "max-w-[85%] rounded-xl px-4 py-3 type-small whitespace-pre-wrap break-words {bubble}"
                                )>{move || message.text.get()}</p>
                            </li>
                        }
                    }
                />
                <Show when=move || thinking.get()>
                    // Three dots pulse in turn. Screen readers get the word.
                    <li class="msg-in flex justify-start">
                        <p class="flex h-11 items-center rounded-xl bg-secondary px-4 text-muted-foreground">
                            <span class="sr-only">{t!(i18n, ask_ai.thinking)}</span>
                            <span aria-hidden="true" class="dots">
                                <span class="[--i:0]"></span>
                                <span class="[--i:1]"></span>
                                <span class="[--i:2]"></span>
                            </span>
                        </p>
                    </li>
                </Show>
            </ol>
        </div>
    }
}

/// The question field and the Send button: a round button with a paper
/// airplane, as tall as the field. Its label is for screen readers. The
/// button is disabled while the field is empty.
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
                // A phone keyboard shows "Send" on its Enter key.
                enterkeyhint="send"
                maxlength=MAX_QUESTION_CHARS.to_string()
                aria-label=move || t_string!(i18n, ask_ai.placeholder)
                placeholder=move || t_string!(i18n, ask_ai.placeholder)
                prop:value=draft
                on:input=move |event| draft.set(event_target_value(&event))
                class="h-11 min-w-0 flex-1 rounded-lg border border-input bg-card px-4 type-body outline-none placeholder:text-muted-foreground focus-visible:border-ring"
            />
            <button
                type="submit"
                aria-label=move || t_string!(i18n, ask_ai.send)
                // Off with nothing to send, and while an answer is on its way.
                disabled=move || pending.get() || draft.with(|text| text.trim().is_empty())
                class=ROUND_SUBMIT
            >
                // The airplane points up and right, so its weight sits off
                // center. One pixel down and left puts it in the middle.
                <Icon name=IconName::Send class="size-[18px] -translate-x-px translate-y-px" />
            </button>
        </form>
    }
}

/// The desktop button that opens the panel: a pill with the icon and the
/// label, at the bottom right of the window. A phone hides it and has the
/// button in its navigation pill instead, so nothing floats over the text.
///
/// It needs no code to hide while an overlay is open: the browser draws a
/// modal `<dialog>` and its dark layer above the rest of the page.
#[component]
pub(crate) fn AskAiButton() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();

    view! {
        <button
            type="button"
            aria-haspopup="dialog"
            on:click=move |_| overlay.open(Overlay::AskAi)
            // `intro`: the button enters last at page load, after the hero.
            class="intro fixed right-6 bottom-6 z-40 hidden h-12 items-center justify-center gap-2 rounded-full border bg-card pr-5 pl-4 transition [--i:8] hover:bg-secondary active:scale-[0.98] lg:inline-flex"
        >
            <Icon name=IconName::MessageCircle class="size-5 text-primary" />
            <span class="type-label-lg">{t!(i18n, quick_menu.ask_ai)}</span>
        </button>
    }
}

#[component]
pub(crate) fn AskAi() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let messages = RwSignal::new(Vec::<Message>::new());
    let draft = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let thinking = RwSignal::new(false);

    // New messages are made in event handlers and in the task that reads the
    // answer. Both run outside of any component, so the text signals are
    // created under this component's owner and live as long as the panel.
    let owner = Owner::current().expect("a component always has an owner");
    let add = move |role: Role, text: String, memory: Memory| {
        let text = owner.with(|| RwSignal::new(text));
        messages.update(|all| all.push(Message { role, text, memory }));
        text
    };

    let send = Callback::new(move |question: String| {
        let question = question.trim().to_string();
        if question.is_empty() || pending.get_untracked() {
            return;
        }
        draft.set(String::new());
        let locale = i18n.get_locale_untracked();
        if question.chars().count() > MAX_QUESTION_CHARS {
            add(Role::Visitor, question, Memory::PanelOnly);
            let note = td_string!(locale, ask_ai.too_long).to_string();
            add(Role::Assistant, note, Memory::PanelOnly);
            return;
        }
        add(Role::Visitor, question, Memory::Kept);
        let turns = history(&messages.get_untracked());
        pending.set(true);
        thinking.set(true);
        let add = add.clone();
        spawn_local(async move {
            // The bubble appears with the first piece of the answer. Until
            // then the panel shows "Thinking…".
            let mut answer: Option<RwSignal<String>> = None;
            if let Ok(stream) = ask(turns, language(locale)).await {
                let mut pieces = stream.into_inner();
                // An error in the middle ends the answer where it is.
                while let Some(Ok(piece)) = pieces.next().await {
                    if let Some(text) = answer {
                        text.update(|text| text.push_str(&piece));
                    } else {
                        thinking.set(false);
                        answer = Some(add(Role::Assistant, piece, Memory::Kept));
                    }
                }
            }
            if answer.is_none() {
                let note = td_string!(locale, ask_ai.error).to_string();
                add(Role::Assistant, note, Memory::PanelOnly);
            }
            thinking.set(false);
            pending.set(false);
        });
    });

    view! {
        <Modal
            overlay=Overlay::AskAi
            label=move || t_string!(i18n, ask_ai.title)
            class="overlay-side m-0 h-dvh w-full lg:ml-auto lg:w-[520px]"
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
                <Conversation messages thinking pending send />
                <Composer draft pending send />
            </div>
        </Modal>
    }
}
