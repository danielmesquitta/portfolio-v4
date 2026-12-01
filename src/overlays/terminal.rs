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

    // Each open starts in the center. The reset happens here and not on close,
    // so the window does not jump while it fades out.
    Effect::new(move |_| {
        if overlay.is_open(Overlay::Terminal) {
            offset.set((0.0, 0.0));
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
            class="w-[min(800px,calc(100vw-2.5rem))]"
            offset
        >
            <div
                node_ref=frame
                class="flex h-[min(520px,calc(100dvh-4rem))] flex-col overflow-hidden rounded-xl border bg-background"
            >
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
            ["Daniel Mesquita. Backend engineer at Reddit."]
        );
    }

    #[test]
    fn output_follows_the_language() {
        assert_eq!(
            lines(run("whoami", Locale::pt)),
            ["Daniel Mesquita. Engenheiro backend no Reddit."]
        );
    }

    #[test]
    fn work_prints_one_line_per_job() {
        let work = lines(run("work", Locale::en));
        assert_eq!(work.len(), 4);
        assert_eq!(work[0], "Reddit · Backend engineer · 2025–present");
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
}
