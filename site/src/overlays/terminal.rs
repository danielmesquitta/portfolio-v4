//! The terminal: a few commands that print facts from the site.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;

use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::site::terminal_window::{
    Host, Line, Log, ResizeHandles, TitleBar, focus, grip, prompt,
};
use crate::components::ui::separator::Separator;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::RESUME_URL;
use crate::logic::terminal::commands::{Outcome, run};

#[component]
pub(crate) fn Terminal() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let lines = RwSignal::new(Vec::<Line>::new());
    let draft = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    let screen = NodeRef::<html::Div>::new();
    let frame = NodeRef::<html::Div>::new();
    // How far the reader has dragged the window from the center.
    let offset = RwSignal::new((0.0, 0.0));
    // The (width, height) the reader gave the window. `None` is the default
    // size, which comes from the classes of the frame.
    let size = RwSignal::new(None::<(f64, f64)>);

    // Each open starts in the center, at the default size. The reset happens
    // here and not on close, so the window does not jump while it fades out.
    Effect::new(move |_| {
        if overlay.is_open(Overlay::Terminal) {
            offset.set((0.0, 0.0));
            size.set(None);
            focus(input);
        }
    });

    // Keep the newest line in view.
    Effect::new(move |_| {
        lines.track();
        if let Some(screen) = screen.get_untracked() {
            screen.set_scroll_top(screen.scroll_height());
        }
    });

    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let command = draft.get_untracked();
        draft.set(String::new());
        let outcome = run(&command, i18n.get_locale_untracked());
        match outcome {
            Outcome::Clear => lines.set(Vec::new()),
            Outcome::Exit => {
                lines.set(Vec::new());
                overlay.close();
            }
            Outcome::Print(output) => lines.update(|all| {
                all.push(Line::Command(command));
                all.extend(output.into_iter().map(Line::Output));
            }),
            Outcome::OpenResume(text) => {
                lines.update(|all| {
                    all.push(Line::Command(command));
                    all.push(Line::Output(text));
                });
                let _ = window().open_with_url_and_target(RESUME_URL, "_blank");
            }
        }
    };

    view! {
        <Modal
            overlay=Overlay::Terminal
            label=move || t_string!(i18n, terminal.title)
            offset
        >
            // The dialog has no size of its own: it is as large as this frame.
            <div
                node_ref=frame
                style:width=move || size.get().map(|(width, _)| format!("{width}px"))
                style:height=move || size.get().map(|(_, height)| format!("{height}px"))
                class="relative h-[min(520px,calc(100dvh-4rem))] w-[min(800px,calc(100vw-2.5rem))]"
            >
                // The round corners clip this box and all that is in it. The
                // handles are outside it, so a press at the tip of a corner
                // resizes the window and does not land on the dark layer.
                <div class="flex size-full flex-col overflow-hidden rounded-xl border bg-background">
                    <TitleBar
                        host=Host::Dialog
                        frame
                        offset
                        input
                        on_close=Callback::new(move |()| overlay.close())
                    />
                    <Separator />
                    <div
                        node_ref=screen
                        on:click=move |_| focus(input)
                        class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto p-5 type-code"
                    >
                        <p class="text-muted-foreground">{t!(i18n, terminal.intro)}</p>
                        <Log lines />
                        <form on:submit=on_submit class="flex items-center gap-2">
                            {prompt()}
                            <input
                                node_ref=input
                                type="text"
                                autofocus=true
                                autocomplete="off"
                                autocapitalize="off"
                                spellcheck="false"
                                aria-label=move || t_string!(i18n, terminal.input_label)
                                prop:value=draft
                                on:input=move |event| draft.set(event_target_value(&event))
                                class="min-w-0 flex-1 bg-transparent caret-primary outline-none"
                            />
                        </form>
                    </div>
                </div>
                {grip()}
                <ResizeHandles host=Host::Dialog frame offset size input />
            </div>
        </Modal>
    }
}
