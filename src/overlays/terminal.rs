//! The terminal: a few commands that print facts from the site.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::ui::separator::Separator;
use crate::i18n::{t, t_string, use_i18n};
use crate::logic::data::RESUME_URL;
use crate::logic::terminal::commands::{Outcome, run};
use crate::logic::terminal::window::{Drag, Handle, Resize};

/// One line on the screen: a command the reader typed, or output.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Command(String),
    Output(String),
}

/// The `$` before each command.
fn prompt() -> impl IntoView {
    view! { <span aria-hidden="true" class="text-primary">"$"</span> }
}

/// The lines printed so far.
#[component]
fn Log(lines: RwSignal<Vec<Line>>) -> impl IntoView {
    view! {
        <div role="log" aria-live="polite" class="flex flex-col gap-2">
            <For
                each=move || lines.get().into_iter().enumerate()
                key=|(index, _)| *index
                children=move |(_, line)| match line {
                    Line::Command(text) => {
                        view! { <p class="line-in flex gap-2 break-all">{prompt()} <span>{text}</span></p> }
                            .into_any()
                    }
                    Line::Output(text) => {
                        view! {
                            <p class="line-in break-words whitespace-pre-wrap text-muted-foreground">{text}</p>
                        }
                            .into_any()
                    }
                }
            />
        </div>
    }
}

/// Moves the keyboard focus to the command input.
fn focus(input: NodeRef<html::Input>) {
    if let Some(input) = input.get_untracked() {
        let _ = input.focus();
    }
}

/// The top row of the window: the name, the close button, and the handle that
/// drags the window.
///
/// `frame` is the whole window, which the drag keeps inside the viewport.
/// `offset` is where the drag writes the new position.
#[component]
fn TitleBar(
    frame: NodeRef<html::Div>,
    offset: RwSignal<(f64, f64)>,
    input: NodeRef<html::Input>,
) -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let title_bar = NodeRef::<html::Div>::new();
    let drag = StoredValue::new(None::<Drag>);

    // A new viewport size can leave the window past an edge, so center it again.
    let resize = window_event_listener(ev::resize, move |_| {
        drag.set_value(None);
        offset.set((0.0, 0.0));
    });
    on_cleanup(move || resize.remove());

    let on_drag_start = move |event: ev::PointerEvent| {
        let on_button = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|element| element.closest("button").ok().flatten().is_some());
        if event.button() != 0 || on_button {
            return;
        }
        let (Some(frame), Some(title_bar), Some(root)) = (
            frame.get_untracked(),
            title_bar.get_untracked(),
            document().document_element(),
        ) else {
            return;
        };
        let rect = frame.get_bounding_client_rect();
        drag.set_value(Some(Drag::start(
            event.pointer_id(),
            (f64::from(event.client_x()), f64::from(event.client_y())),
            offset.get_untracked(),
            (rect.left(), rect.top(), rect.right(), rect.bottom()),
            (
                f64::from(root.client_width()),
                f64::from(root.client_height()),
            ),
        )));
        // With the capture, the title bar gets the move events even when the
        // pointer is outside it. Fails only when the pointer is already gone.
        let _ = title_bar.set_pointer_capture(event.pointer_id());
    };

    let on_drag_move = move |event: ev::PointerEvent| {
        if let Some(drag) = drag.get_value()
            && drag.pointer_id == event.pointer_id()
        {
            offset.set(drag.offset_at((f64::from(event.client_x()), f64::from(event.client_y()))));
        }
    };

    // The press took the focus from the input. Give it back, so the reader can
    // type at once.
    let on_drag_end = move |_: ev::PointerEvent| {
        if drag.get_value().is_some() {
            drag.set_value(None);
            focus(input);
        }
    };

    // `touch-none` stops a finger from scrolling the page instead of dragging.
    view! {
        <div
            node_ref=title_bar
            on:pointerdown=on_drag_start
            on:pointermove=on_drag_move
            on:pointerup=on_drag_end
            on:pointercancel=on_drag_end
            on:lostpointercapture=on_drag_end
            class="flex h-12 shrink-0 cursor-grab touch-none items-center justify-between bg-card px-5 select-none active:cursor-grabbing"
        >
            <p class="type-code text-muted-foreground">"daniel@portfolio"</p>
            <button
                type="button"
                aria-label=move || t_string!(i18n, terminal.close)
                on:click=move |_| overlay.close()
                class="cursor-pointer text-muted-foreground transition-colors hover:text-foreground"
            >
                <Icon name=IconName::X class="size-[18px]" />
            </button>
        </div>
    }
}

// The CSS classes of a handle are view code, so this part of `Handle` is here
// and not in `logic/terminal/window.rs`.
impl Handle {
    /// Where the handle is in the window, and the pointer it shows. The
    /// bottom-right corner is larger, because it covers the grip mark.
    fn class(self) -> &'static str {
        match self {
            Self::Top => "inset-x-0 top-0 h-1.5 cursor-ns-resize",
            Self::Right => "inset-y-0 right-0 w-1.5 cursor-ew-resize",
            Self::Bottom => "inset-x-0 bottom-0 h-1.5 cursor-ns-resize",
            Self::Left => "inset-y-0 left-0 w-1.5 cursor-ew-resize",
            Self::TopLeft => "top-0 left-0 size-3.5 cursor-nwse-resize",
            Self::TopRight => "top-0 right-0 size-3.5 cursor-nesw-resize",
            Self::BottomLeft => "bottom-0 left-0 size-3.5 cursor-nesw-resize",
            Self::BottomRight => "right-0 bottom-0 size-5 cursor-nwse-resize",
        }
    }
}

/// The edges and corners of the window, which resize it.
///
/// `frame` is the whole window. A resize writes the new size to `size` and
/// moves `offset`, so the side across from the handle stays where it is.
#[component]
fn ResizeHandles(
    frame: NodeRef<html::Div>,
    offset: RwSignal<(f64, f64)>,
    size: RwSignal<Option<(f64, f64)>>,
    input: NodeRef<html::Input>,
) -> impl IntoView {
    let resize = StoredValue::new(None::<Resize>);

    // The size the reader chose may not fit a new viewport, so use the default
    // size again.
    let viewport_resize = window_event_listener(ev::resize, move |_| {
        resize.set_value(None);
        size.set(None);
    });
    on_cleanup(move || viewport_resize.remove());

    let on_resize_start = move |handle: Handle, event: ev::PointerEvent| {
        if event.button() != 0 {
            return;
        }
        // A handle has no children, so the target is the handle.
        let (Some(frame), Some(root), Some(target)) = (
            frame.get_untracked(),
            document().document_element(),
            event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok()),
        ) else {
            return;
        };
        let rect = frame.get_bounding_client_rect();
        resize.set_value(Some(Resize {
            pointer_id: event.pointer_id(),
            handle,
            pointer: (f64::from(event.client_x()), f64::from(event.client_y())),
            origin: offset.get_untracked(),
            window: (rect.left(), rect.top(), rect.right(), rect.bottom()),
            viewport: (
                f64::from(root.client_width()),
                f64::from(root.client_height()),
            ),
        }));
        // With the capture, the handle gets the move events even when the
        // pointer is outside it. Fails only when the pointer is already gone.
        let _ = target.set_pointer_capture(event.pointer_id());
    };

    let on_resize_move = move |event: ev::PointerEvent| {
        if let Some(resize) = resize.get_value()
            && resize.pointer_id == event.pointer_id()
        {
            let placement = resize.at((f64::from(event.client_x()), f64::from(event.client_y())));
            size.set(Some(placement.size));
            offset.set(placement.offset);
        }
    };

    // The press took the focus from the input. Give it back, so the reader can
    // type at once.
    let on_resize_end = move |_: ev::PointerEvent| {
        if resize.get_value().is_some() {
            resize.set_value(None);
            focus(input);
        }
    };

    // `touch-none` stops a finger from scrolling the page instead of resizing.
    Handle::ALL
        .into_iter()
        .map(|handle| {
            view! {
                <div
                    on:pointerdown=move |event| on_resize_start(handle, event)
                    on:pointermove=on_resize_move
                    on:pointerup=on_resize_end
                    on:pointercancel=on_resize_end
                    on:lostpointercapture=on_resize_end
                    class=format!("absolute z-10 touch-none select-none {}", handle.class())
                ></div>
            }
        })
        .collect_view()
}

/// The mark in the bottom-right corner that says the window can be resized.
/// The corner handle is above it and takes the press.
fn grip() -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 12 12"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            aria-hidden="true"
            focusable="false"
            class="pointer-events-none absolute right-[5px] bottom-[5px] size-3 text-muted-foreground"
        >
            <path d="M11 5 5 11" />
            <path d="M11 9 9 11" />
        </svg>
    }
}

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
                    <TitleBar frame offset input />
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
                <ResizeHandles frame offset size input />
            </div>
        </Modal>
    }
}
