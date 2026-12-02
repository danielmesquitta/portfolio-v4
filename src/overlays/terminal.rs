//! The terminal: a few commands that print facts from the site.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use crate::components::site::icon::{Icon, IconName};
use crate::components::site::modal::{Modal, Overlay, use_overlay};
use crate::components::ui::separator::Separator;
use crate::data::{EMAIL, GITHUB_URL, LINKEDIN_URL, RESUME_URL, STACK};
use crate::i18n::{Locale, t, t_string, td_string, use_i18n};

/// The commands, in the order `help` lists them.
pub(crate) const COMMANDS: [&str; 9] = [
    "help",
    "whoami",
    "work",
    "stack",
    "education",
    "contact",
    "resume",
    "clear",
    "exit",
];

/// What a command does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Print these lines.
    Print(Vec<String>),
    /// Print this line and open the resume in a new tab.
    OpenResume(String),
    /// Remove all lines.
    Clear,
    /// Close the terminal.
    Exit,
}

/// Runs one command. Command names are English in every language; the output
/// follows `locale`.
pub(crate) fn run(input: &str, locale: Locale) -> Outcome {
    let command = input.trim();
    let line = |text: &str| text.to_string();
    match command.to_lowercase().as_str() {
        "" => Outcome::Print(Vec::new()),
        "help" => Outcome::Print(vec![COMMANDS.join("  ")]),
        "whoami" => Outcome::Print(vec![line(td_string!(locale, terminal.whoami))]),
        // A card's `title` is the company and its `meta` is the role and the
        // years. One line joins them.
        "work" => Outcome::Print(vec![
            format!(
                "{} · {}",
                td_string!(locale, work.reddit.title),
                td_string!(locale, work.reddit.meta)
            ),
            format!(
                "{} · {}",
                td_string!(locale, work.sword.title),
                td_string!(locale, work.sword.meta)
            ),
            format!(
                "{} · {}",
                td_string!(locale, work.moss.title),
                td_string!(locale, work.moss.meta)
            ),
            format!(
                "{} · {}",
                td_string!(locale, work.flowlab.title),
                td_string!(locale, work.flowlab.meta)
            ),
        ]),
        "stack" => Outcome::Print(vec![STACK.join("  ")]),
        "education" => Outcome::Print(vec![
            format!(
                "USP · {} · 2026–2027",
                td_string!(locale, education.usp_title)
            ),
            format!(
                "Estácio · {} · 2023–2025",
                td_string!(locale, education.estacio_title)
            ),
            format!(
                "UFU · {} · 2021–2022",
                td_string!(locale, education.ufu_title)
            ),
        ]),
        "contact" => Outcome::Print(vec![
            td_string!(locale, terminal.contact, email = EMAIL),
            format!("LinkedIn: {LINKEDIN_URL}"),
            format!("GitHub: {GITHUB_URL}"),
        ]),
        "resume" => Outcome::OpenResume(line(td_string!(locale, terminal.resume))),
        "clear" => Outcome::Clear,
        "exit" => Outcome::Exit,
        _ => Outcome::Print(vec![td_string!(
            locale,
            terminal.unknown,
            command = command
        )]),
    }
}

/// One drag of the window: from the press on the title bar to the release.
///
/// Every pair is (x, y) in pixels. An offset is the distance of the window
/// from the center of the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    /// The pointer that started the drag. Other pointers do not move the window.
    pointer_id: i32,
    /// Where the pointer was at the press.
    pointer: (f64, f64),
    /// The offset of the window at the press.
    origin: (f64, f64),
    /// The lowest offset that keeps the window in the viewport.
    min: (f64, f64),
    /// The highest offset that keeps the window in the viewport.
    max: (f64, f64),
}

impl Drag {
    /// Starts a drag. `window` is the box of the terminal window as (left,
    /// top, right, bottom), and `viewport` is the (width, height) of the page
    /// area. A window that already passes an edge cannot move on that axis.
    fn start(
        pointer_id: i32,
        pointer: (f64, f64),
        origin: (f64, f64),
        window: (f64, f64, f64, f64),
        viewport: (f64, f64),
    ) -> Self {
        let (left, top, right, bottom) = window;
        let room_right = (viewport.0 - right).max(0.0);
        let room_below = (viewport.1 - bottom).max(0.0);
        Self {
            pointer_id,
            pointer,
            origin,
            min: (origin.0 - left.max(0.0), origin.1 - top.max(0.0)),
            max: (origin.0 + room_right, origin.1 + room_below),
        }
    }

    /// The offset of the window when the pointer is at `pointer`.
    fn offset_at(&self, pointer: (f64, f64)) -> (f64, f64) {
        let x = self.origin.0 + pointer.0 - self.pointer.0;
        let y = self.origin.1 + pointer.1 - self.pointer.1;
        (
            x.clamp(self.min.0, self.max.0),
            y.clamp(self.min.1, self.max.1),
        )
    }
}

/// The smallest window a resize allows, in pixels (width, height). It still
/// shows the title bar and a few lines of 40 characters.
const MIN_SIZE: (f64, f64) = (360.0, 240.0);

/// A side of the window on one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The left side, or the top.
    Start,
    /// The right side, or the bottom.
    End,
}

/// A zone on the border of the window that resizes it: an edge or a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handle {
    Top,
    Right,
    Bottom,
    Left,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Handle {
    /// Every handle. The corners come last, so they sit above the ends of the
    /// edges on the page.
    const ALL: [Self; 8] = [
        Self::Top,
        Self::Right,
        Self::Bottom,
        Self::Left,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// The side this handle moves on the horizontal axis, if any.
    fn x(self) -> Option<Side> {
        match self {
            Self::Left | Self::TopLeft | Self::BottomLeft => Some(Side::Start),
            Self::Right | Self::TopRight | Self::BottomRight => Some(Side::End),
            Self::Top | Self::Bottom => None,
        }
    }

    /// The side this handle moves on the vertical axis, if any.
    fn y(self) -> Option<Side> {
        match self {
            Self::Top | Self::TopLeft | Self::TopRight => Some(Side::Start),
            Self::Bottom | Self::BottomLeft | Self::BottomRight => Some(Side::End),
            Self::Left | Self::Right => None,
        }
    }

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

/// The size of the window and its offset from the center of the viewport.
/// Both are (x, y) in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    size: (f64, f64),
    offset: (f64, f64),
}

/// One resize of the window: from the press on a handle to the release.
///
/// Every pair is (x, y) in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Resize {
    /// The pointer that started the resize. Other pointers do not resize.
    pointer_id: i32,
    /// The handle under the pointer at the press.
    handle: Handle,
    /// Where the pointer was at the press.
    pointer: (f64, f64),
    /// The offset of the window at the press.
    origin: (f64, f64),
    /// The box of the window at the press: (left, top, right, bottom).
    window: (f64, f64, f64, f64),
    /// The (width, height) of the page area.
    viewport: (f64, f64),
}

impl Resize {
    /// The size and the offset of the window when the pointer is at `pointer`.
    ///
    /// Only the sides of the handle move. The browser keeps the window in the
    /// center, so a new size alone would move both sides by half of the
    /// change. The offset moves by the same half, and the other side stays.
    fn at(&self, pointer: (f64, f64)) -> Placement {
        let (left, top, right, bottom) = self.window;
        let (new_left, new_right) = stretch(
            self.handle.x(),
            (left, right),
            pointer.0 - self.pointer.0,
            self.viewport.0,
            MIN_SIZE.0,
        );
        let (new_top, new_bottom) = stretch(
            self.handle.y(),
            (top, bottom),
            pointer.1 - self.pointer.1,
            self.viewport.1,
            MIN_SIZE.1,
        );
        Placement {
            size: (new_right - new_left, new_bottom - new_top),
            offset: (
                self.origin.0 + (new_left - left + new_right - right) / 2.0,
                self.origin.1 + (new_top - top + new_bottom - bottom) / 2.0,
            ),
        }
    }
}

/// Moves one side of the window by `delta` on one axis. `span` is the (start,
/// end) of the window on that axis.
///
/// The side stops at the edge of the viewport (0 or `limit`), and where the
/// window would be shorter than `min`. A window that is already past an edge,
/// or shorter than `min`, does not go further.
fn stretch(side: Option<Side>, span: (f64, f64), delta: f64, limit: f64, min: f64) -> (f64, f64) {
    let (start, end) = span;
    let min = min.min(end - start);
    match side {
        None => span,
        Some(Side::Start) => ((start + delta).clamp(start.min(0.0), end - min), end),
        Some(Side::End) => (start, (end + delta).clamp(start + min, end.max(limit))),
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(outcome: Outcome) -> Vec<String> {
        match outcome {
            Outcome::Print(lines) => lines,
            other => panic!("expected printed lines, got {other:?}"),
        }
    }

    #[test]
    fn help_lists_every_command() {
        assert_eq!(
            lines(run("help", Locale::en)),
            ["help  whoami  work  stack  education  contact  resume  clear  exit"]
        );
    }

    #[test]
    fn commands_ignore_case_and_spaces() {
        assert_eq!(
            lines(run("  WhoAmI ", Locale::en)),
            ["Daniel Mesquita. Software Engineer at Reddit."]
        );
    }

    #[test]
    fn output_follows_the_language() {
        assert_eq!(
            lines(run("whoami", Locale::pt)),
            ["Daniel Mesquita. Engenheiro de Software no Reddit."]
        );
    }

    #[test]
    fn work_prints_one_line_per_job() {
        let work = lines(run("work", Locale::en));
        assert_eq!(work.len(), 4);
        assert_eq!(work[0], "Reddit · Backend software engineer · 2025–present");
    }

    #[test]
    fn an_unknown_command_names_itself() {
        assert_eq!(
            lines(run("deploy", Locale::en)),
            ["Command not found: deploy. Type \"help\" to list the commands."]
        );
    }

    #[test]
    fn control_commands() {
        assert_eq!(run("clear", Locale::en), Outcome::Clear);
        assert_eq!(run("exit", Locale::en), Outcome::Exit);
        assert!(matches!(run("resume", Locale::en), Outcome::OpenResume(_)));
        assert_eq!(run("   ", Locale::en), Outcome::Print(Vec::new()));
    }

    /// A press at (500, 200) on an 800×520 window in the center of a 1440×900
    /// viewport. The window has 320 px of room on each side, and 190 px above
    /// and below.
    fn drag_from_center() -> Drag {
        Drag::start(
            1,
            (500.0, 200.0),
            (0.0, 0.0),
            (320.0, 190.0, 1120.0, 710.0),
            (1440.0, 900.0),
        )
    }

    #[test]
    fn the_window_follows_the_pointer() {
        assert_eq!(drag_from_center().offset_at((600.0, 150.0)), (100.0, -50.0));
    }

    #[test]
    fn the_window_stops_at_each_edge_of_the_viewport() {
        let drag = drag_from_center();
        assert_eq!(drag.offset_at((-2000.0, -2000.0)), (-320.0, -190.0));
        assert_eq!(drag.offset_at((4000.0, 4000.0)), (320.0, 190.0));
    }

    #[test]
    fn a_second_drag_starts_from_where_the_first_one_ended() {
        // The window is already 100 px right and 50 px up.
        let drag = Drag::start(
            1,
            (600.0, 150.0),
            (100.0, -50.0),
            (420.0, 140.0, 1220.0, 660.0),
            (1440.0, 900.0),
        );
        assert_eq!(drag.offset_at((600.0, 150.0)), (100.0, -50.0));
        assert_eq!(drag.offset_at((4000.0, -4000.0)), (320.0, -190.0));
    }

    #[test]
    fn a_window_larger_than_the_viewport_does_not_move() {
        let drag = Drag::start(
            1,
            (100.0, 20.0),
            (0.0, 0.0),
            (-10.0, -10.0, 410.0, 610.0),
            (400.0, 600.0),
        );
        assert_eq!(drag.offset_at((300.0, 300.0)), (0.0, 0.0));
    }

    /// A press at (1000, 500) on `handle` of an 800×520 window in the center
    /// of a 1440×900 viewport. The window has 320 px of room on each side, and
    /// 190 px above and below.
    fn resize_from_center(handle: Handle) -> Resize {
        Resize {
            pointer_id: 1,
            handle,
            pointer: (1000.0, 500.0),
            origin: (0.0, 0.0),
            window: (320.0, 190.0, 1120.0, 710.0),
            viewport: (1440.0, 900.0),
        }
    }

    /// The box of the window, (left, top, right, bottom), that `placement`
    /// gives in a 1440×900 viewport.
    fn window_box(placement: Placement) -> (f64, f64, f64, f64) {
        let left = (1440.0 - placement.size.0) / 2.0 + placement.offset.0;
        let top = (900.0 - placement.size.1) / 2.0 + placement.offset.1;
        (left, top, left + placement.size.0, top + placement.size.1)
    }

    #[test]
    fn the_right_edge_follows_the_pointer_and_the_left_edge_stays() {
        let placement = resize_from_center(Handle::Right).at((1100.0, 700.0));
        assert_eq!(placement.size, (900.0, 520.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1220.0, 710.0));
    }

    #[test]
    fn the_left_edge_follows_the_pointer_and_the_right_edge_stays() {
        let placement = resize_from_center(Handle::Left).at((900.0, 700.0));
        assert_eq!(placement.size, (900.0, 520.0));
        assert_eq!(window_box(placement), (220.0, 190.0, 1120.0, 710.0));
    }

    #[test]
    fn a_corner_moves_its_two_sides() {
        let placement = resize_from_center(Handle::TopRight).at((1050.0, 450.0));
        assert_eq!(window_box(placement), (320.0, 140.0, 1170.0, 710.0));
        let placement = resize_from_center(Handle::BottomLeft).at((950.0, 550.0));
        assert_eq!(window_box(placement), (270.0, 190.0, 1120.0, 760.0));
    }

    #[test]
    fn each_side_stops_at_the_edge_of_the_viewport() {
        let placement = resize_from_center(Handle::BottomRight).at((9000.0, 9000.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1440.0, 900.0));
        let placement = resize_from_center(Handle::TopLeft).at((-9000.0, -9000.0));
        assert_eq!(window_box(placement), (0.0, 0.0, 1120.0, 710.0));
    }

    #[test]
    fn the_window_stops_at_the_smallest_size() {
        let placement = resize_from_center(Handle::BottomRight).at((-9000.0, -9000.0));
        assert_eq!(placement.size, MIN_SIZE);
        assert_eq!(window_box(placement), (320.0, 190.0, 680.0, 430.0));
        let placement = resize_from_center(Handle::TopLeft).at((9000.0, 9000.0));
        assert_eq!(placement.size, MIN_SIZE);
        assert_eq!(window_box(placement), (760.0, 470.0, 1120.0, 710.0));
    }

    #[test]
    fn a_second_resize_starts_from_where_the_first_one_ended() {
        // The right edge is already 100 px further right.
        let resize = Resize {
            pointer_id: 1,
            handle: Handle::Bottom,
            pointer: (700.0, 710.0),
            origin: (50.0, 0.0),
            window: (320.0, 190.0, 1220.0, 710.0),
            viewport: (1440.0, 900.0),
        };
        let placement = resize.at((700.0, 760.0));
        assert_eq!(window_box(placement), (320.0, 190.0, 1220.0, 760.0));
    }

    #[test]
    fn a_window_smaller_than_the_smallest_size_does_not_shrink() {
        let resize = Resize {
            pointer_id: 1,
            handle: Handle::BottomRight,
            pointer: (340.0, 220.0),
            origin: (0.0, 0.0),
            window: (20.0, 20.0, 340.0, 220.0),
            viewport: (360.0, 240.0),
        };
        assert_eq!(resize.at((0.0, 0.0)).size, (320.0, 200.0));
    }
}
