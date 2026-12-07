//! The parts of a terminal window: the title bar, the printed lines, and the
//! handles that move and resize it.
//!
//! Two views use them. The terminal overlay (`src/overlays/terminal.rs`) is a
//! dialog in the center of the viewport. The terminal of the "not found" page
//! (`src/sections/lost_request.rs`) is a box in the page.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::components::site::icon::{Icon, IconName};
use crate::i18n::{t_string, use_i18n};
use crate::logic::terminal::window::{Anchor, Drag, Handle, Resize};

/// Where a terminal window is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    /// In a `<dialog>`, which the browser keeps in the center of the viewport.
    Dialog,
    /// In the page. From 1024 px the layout holds the window by its top-left
    /// corner and the visitor can move it. Below that, it is a normal block
    /// of the page and cannot move.
    Page,
}

impl Host {
    /// The point of the window that the layout holds in place.
    fn anchor(self) -> Anchor {
        match self {
            Self::Dialog => Anchor::Center,
            Self::Page => Anchor::TopLeft,
        }
    }

    /// Whether the visitor can move the window now.
    fn movable(self) -> bool {
        match self {
            Self::Dialog => true,
            Self::Page => at_desktop_width(),
        }
    }

    /// The classes of the title bar. `touch-none` stops a finger from
    /// scrolling the page instead of dragging the window.
    fn title_bar_class(self) -> &'static str {
        match self {
            Self::Dialog => {
                "flex h-12 shrink-0 cursor-grab touch-none items-center justify-between bg-card px-5 select-none active:cursor-grabbing"
            }
            Self::Page => {
                "flex h-12 shrink-0 items-center justify-between bg-card px-4 lg:cursor-grab lg:touch-none lg:px-5 lg:select-none lg:active:cursor-grabbing"
            }
        }
    }

    /// The classes of the close button. A window in the page of a phone
    /// cannot close: the phone has no control that opens it again.
    fn close_class(self) -> &'static str {
        match self {
            Self::Dialog => {
                "cursor-pointer text-muted-foreground transition-colors hover:text-foreground"
            }
            Self::Page => {
                "cursor-pointer text-muted-foreground transition-colors hover:text-foreground max-lg:hidden"
            }
        }
    }
}

/// Whether the viewport is 1024 px wide or more: the width where the layout
/// changes from phone to desktop (`lg` in the CSS classes).
pub(crate) fn at_desktop_width() -> bool {
    window()
        .match_media("(min-width: 64rem)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}

/// The terminal that a page has in its own content.
///
/// A page with such a terminal provides this as context. "Open terminal" in
/// the quick menu then opens that terminal, and not the terminal overlay.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PageTerminal {
    opens: Trigger,
    /// Whether the visitor has closed the terminal. The page shows the button
    /// that opens it only then.
    pub(crate) closed: RwSignal<bool>,
    /// The button of the page that opens the terminal. It gets the keyboard
    /// focus when the terminal closes.
    pub(crate) opener: NodeRef<html::Button>,
}

impl PageTerminal {
    pub(crate) fn new() -> Self {
        Self {
            opens: Trigger::new(),
            closed: RwSignal::new(false),
            opener: NodeRef::new(),
        }
    }

    /// Shows the terminal again, from its first lines.
    pub(crate) fn reopen(self) {
        self.opens.notify();
    }

    /// Makes the effect that calls this run again at each `reopen`.
    pub(crate) fn track_opens(self) {
        self.opens.track();
    }
}

/// One line on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// A command the reader typed.
    Command(String),
    /// A line of output.
    Output(String),
    /// The output of a command that lists links. The view that owns the
    /// terminal gives the links to `Log` as `listing`.
    Links,
}

/// The `$` before each command.
pub(crate) fn prompt() -> impl IntoView {
    view! { <span aria-hidden="true" class="text-primary">"$"</span> }
}

/// The lines printed so far. `listing` draws each `Line::Links`.
#[component]
pub(crate) fn Log(
    lines: RwSignal<Vec<Line>>,
    #[prop(optional, into)] listing: ViewFn,
) -> impl IntoView {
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
                    Line::Links => view! { <div class="line-in">{listing.run()}</div> }.into_any(),
                }
            />
        </div>
    }
}

/// Moves the keyboard focus to the command input.
pub(crate) fn focus(input: NodeRef<html::Input>) {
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
pub(crate) fn TitleBar(
    host: Host,
    frame: NodeRef<html::Div>,
    offset: RwSignal<(f64, f64)>,
    input: NodeRef<html::Input>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let title_bar = NodeRef::<html::Div>::new();
    let drag = StoredValue::new(None::<Drag>);

    // A new viewport size can leave the window past an edge, so put it back
    // where the layout has it.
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
        if event.button() != 0 || on_button || !host.movable() {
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

    view! {
        <div
            node_ref=title_bar
            on:pointerdown=on_drag_start
            on:pointermove=on_drag_move
            on:pointerup=on_drag_end
            on:pointercancel=on_drag_end
            on:lostpointercapture=on_drag_end
            class=host.title_bar_class()
        >
            <p class="type-code text-muted-foreground">"daniel@portfolio"</p>
            <button
                type="button"
                aria-label=move || t_string!(i18n, terminal.close)
                on:click=move |_| on_close.run(())
                class=host.close_class()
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
pub(crate) fn ResizeHandles(
    host: Host,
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
            anchor: host.anchor(),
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
pub(crate) fn grip() -> impl IntoView {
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
