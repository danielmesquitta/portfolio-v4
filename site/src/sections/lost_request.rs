//! The terminal of the "not found" page: it shows the address that the
//! visitor opened, lists the sections of the home page, and takes commands
//! that open them.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::components::site::layout::EXTERNAL;
use crate::components::site::terminal_window::{
    Host, Line, Log, PageTerminal, ResizeHandles, TitleBar, at_desktop_width, focus, grip, prompt,
};
use crate::components::ui::separator::Separator;
use crate::i18n::{Locale, t, t_string, use_i18n};
use crate::logic::locale::section_href;
use crate::logic::not_found::commands::{Outcome, run};
use crate::logic::not_found::listing::listed_pages;
use crate::logic::not_found::typed_path::typed_path;

/// The names of the pages, as links: the output of `ls`.
fn page_links(locale: Locale) -> impl IntoView {
    let links = listed_pages(locale)
        .into_iter()
        .map(|page| {
            view! {
                <li>
                    // `external`: the browser loads the home page and scrolls
                    // to the section (see `section_link_rel`).
                    <a
                        href=section_href(locale, page.id)
                        rel=EXTERNAL
                        // On a phone the tap area is 34 px tall, not 50 px: the
                        // rows of the list are 34 px apart, and the areas of
                        // two rows must not overlap.
                        class="tap-area underline decoration-muted-foreground underline-offset-4 transition-colors hover:text-primary max-lg:inline-block max-lg:after:-inset-y-1.5"
                    >
                        {page.name}
                    </a>
                </li>
            }
        })
        .collect_view();
    // The names are two characters apart, and a name that does not fit goes to
    // the next row. A phone has more space between two rows, for the tap areas.
    view! { <ul class="flex flex-wrap gap-x-[2ch] gap-y-3 lg:gap-y-2">{links}</ul> }
}

/// The hint in the empty command line: `cd` and the name of the Work page.
fn hint(locale: Locale) -> String {
    let work = listed_pages(locale)
        .into_iter()
        .find(|page| page.id == "work")
        .map_or_default(|page| page.name);
    format!("cd {work}")
}

/// What the terminal shows and where its window is.
#[derive(Clone, Copy)]
struct Session {
    /// Whether the lines that the page starts with show. `clear` removes them.
    first_lines: RwSignal<bool>,
    /// The lines of the commands that the visitor typed.
    lines: RwSignal<Vec<Line>>,
    input: NodeRef<html::Input>,
    /// How far the visitor has moved the window from its place in the layout.
    offset: RwSignal<(f64, f64)>,
    /// The (width, height) the visitor gave the window. `None` is the size of
    /// its place in the layout.
    size: RwSignal<Option<(f64, f64)>>,
    /// The terminal as the rest of the page knows it.
    terminal: PageTerminal,
}

impl Session {
    fn new(terminal: PageTerminal) -> Self {
        Self {
            first_lines: RwSignal::new(true),
            lines: RwSignal::new(Vec::new()),
            input: NodeRef::new(),
            offset: RwSignal::new((0.0, 0.0)),
            size: RwSignal::new(None),
            terminal,
        }
    }

    /// Shows the first lines again, and no other line.
    fn restart(self) {
        self.first_lines.set(true);
        self.lines.set(Vec::new());
    }

    /// Shows the window from its first lines, place, and size.
    fn open(self) {
        self.restart();
        self.offset.set((0.0, 0.0));
        self.size.set(None);
        self.terminal.closed.set(false);
    }

    /// Hides the window, and moves the focus to the button that shows it
    /// again.
    fn close(self) {
        let terminal = self.terminal;
        terminal.closed.set(true);
        // The button shows only now. One frame later it can take the focus.
        request_animation_frame(move || {
            if let Some(opener) = terminal.opener.get_untracked() {
                let _ = opener.focus();
            }
        });
    }

    /// Runs the command in the command line.
    fn submit(self, locale: Locale) {
        let Some(field) = self.input.get_untracked() else {
            return;
        };
        let command = field.value();
        let outcome = run(&command, locale);
        // A command that opens a page stays in the command line while the
        // browser loads that page. A new, empty command line would show its
        // hint for a moment, and the hint looks like one more command.
        if !matches!(outcome, Outcome::GoTo(_)) {
            field.set_value("");
        }
        match outcome {
            Outcome::Clear => {
                self.first_lines.set(false);
                self.lines.set(Vec::new());
            }
            // A phone has no button that shows a hidden terminal.
            Outcome::Exit if at_desktop_width() => self.close(),
            Outcome::Exit => self.restart(),
            Outcome::Print(output) => self.lines.update(|all| {
                all.push(Line::Command(command));
                all.extend(output.into_iter().map(Line::Output));
            }),
            Outcome::List => self.lines.update(|all| {
                all.push(Line::Command(command));
                all.push(Line::Links);
            }),
            // Loads the home page at that section.
            Outcome::GoTo(id) => {
                let _ = window().location().set_href(&section_href(locale, id));
            }
        }
    }
}

/// The lines that the page starts with: the address that the visitor opened,
/// the list of pages, and the reason.
#[component]
fn FirstLines(shown: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();

    // Only the browser knows the address. `make build` writes this page to a
    // file once, at `/404`, and Cloudflare serves that file at every unknown
    // address. So the server leaves the address out, and the browser adds it
    // when the page becomes interactive (effects run only in the browser).
    let location = use_location();
    let path = RwSignal::new(None::<String>);
    Effect::new(move |_| path.set(Some(typed_path(&location.pathname.get()))));

    view! {
        <div class="flex flex-col gap-2" class:hidden=move || !shown.get()>
            <p class="flex gap-2 break-all">{prompt()} <span>"cd " {move || path.get()}</span></p>
            <p class="break-words text-muted-foreground">
                {t!(i18n, not_found.error)} {move || path.get().map(|path| format!(": {path}"))}
            </p>
            <p class="flex gap-2">{prompt()} <span>"ls"</span></p>
            {move || page_links(i18n.get_locale())}
            <p class="flex gap-2">{prompt()} <span>"cat reason.txt"</span></p>
            <p class="text-muted-foreground">{t!(i18n, not_found.reason)}</p>
        </div>
    }
}

/// The line where the visitor types a command.
#[component]
fn CommandLine(session: Session) -> impl IntoView {
    let i18n = use_i18n();
    let on_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.submit(i18n.get_locale_untracked());
    };

    view! {
        <form on:submit=on_submit class="flex items-center gap-2">
            {prompt()}
            // This box cuts the part of the input that is wider than the line
            // on a phone.
            <div class="min-w-0 flex-1 overflow-hidden">
                // iOS zooms the page when an input with a font under 16 px
                // takes the focus. So on a phone the input has a 16 px font,
                // and a scale draws it at the 14 px of the other lines.
                <input
                    node_ref=session.input
                    type="text"
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    aria-label=move || t_string!(i18n, terminal.input_label)
                    placeholder=move || hint(i18n.get_locale())
                    class="block w-full bg-transparent caret-primary outline-none placeholder:text-muted-foreground max-lg:w-[114.286%] max-lg:origin-left max-lg:scale-[0.875] max-lg:text-[16px]/[22.4px]"
                />
            </div>
        </form>
    }
}

/// The terminal window of the "not found" page.
///
/// On desktop it floats above the right half of the page: the visitor can
/// drag it, resize it, and close it. On a phone it is a block of the page.
/// The page provides [`PageTerminal`], which shows the window again from its
/// first lines.
#[component]
pub(crate) fn LostRequest() -> impl IntoView {
    let i18n = use_i18n();
    let terminal = expect_context::<PageTerminal>();
    let session = Session::new(terminal);
    let Session {
        lines,
        input,
        offset,
        size,
        ..
    } = session;
    let screen = NodeRef::<html::Div>::new();
    let frame = NodeRef::<html::Div>::new();

    // Runs when the page becomes interactive, and at each "Open terminal".
    // On desktop the command line takes the keyboard focus. A phone does
    // not, because the focus would open its keyboard.
    Effect::new(move |_| {
        terminal.track_opens();
        session.open();
        if at_desktop_width() {
            // One frame later the window shows again, and a dialog that just
            // closed has given the focus back to where it was.
            request_animation_frame(move || focus(input));
        }
    });

    // Keep the newest line in view.
    Effect::new(move |_| {
        lines.track();
        if let Some(screen) = screen.get_untracked() {
            screen.set_scroll_top(screen.scroll_height());
        }
    });

    view! {
        // The place of the window in the layout. On desktop it is the right
        // half, from the top of the letters of the headline (28 px below its
        // box) to the bottom of the buttons. The window is positioned inside
        // it, so a drag or a resize never moves the rest of the page. The
        // place itself takes no clicks, and it is above the navigation pill.
        <div class="intro relative [--i:4] lg:pointer-events-none lg:z-50 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:mt-7">
            <section
                aria-label=move || t_string!(i18n, terminal.title)
                data-closed=move || terminal.closed.get().then_some("")
                style:left=move || format!("{}px", offset.get().0)
                style:top=move || format!("{}px", offset.get().1)
                style:width=move || size.get().map(|(width, _)| format!("{width}px"))
                style:height=move || size.get().map(|(_, height)| format!("{height}px"))
                class="page-window lg:pointer-events-auto lg:absolute lg:size-full lg:data-[closed]:hidden"
            >
                <div node_ref=frame class="relative lg:size-full">
                    // The round corners clip this box and all that is in it.
                    // On a phone the box grows with its lines up to 480 px.
                    <div class="flex max-h-[30rem] flex-col overflow-hidden rounded-xl border bg-background lg:size-full lg:max-h-none">
                        <TitleBar
                            host=Host::Page
                            frame
                            offset
                            input
                            on_close=Callback::new(move |()| session.close())
                        />
                        <Separator />
                        // An empty log takes back the gap above it, so
                        // the command line follows the first lines at the
                        // normal distance. It is not hidden: a screen reader
                        // reads new lines only in a log that it already
                        // knows.
                        <div
                            node_ref=screen
                            on:click=move |_| focus(input)
                            class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto p-4 type-code lg:p-5 [&>[role=log]:empty]:-mt-2"
                        >
                            <FirstLines shown=session.first_lines />
                            <Log lines listing=move || page_links(i18n.get_locale()) />
                            <CommandLine session />
                        </div>
                    </div>
                    <div class="max-lg:hidden">
                        {grip()} <ResizeHandles host=Host::Page frame offset size input />
                    </div>
                </div>
            </section>
        </div>
    }
    // One plain type for the whole window. Without it, the type of the page
    // holds the type of every element here, and gets too deep for the
    // compiler in the coverage build.
    .into_any()
}
