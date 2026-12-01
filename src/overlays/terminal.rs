//! The terminal: a few commands that print facts from the site.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;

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
        "work" => Outcome::Print(vec![
            line(td_string!(locale, work.reddit.meta)),
            line(td_string!(locale, work.sword.meta)),
            line(td_string!(locale, work.moss.meta)),
            line(td_string!(locale, work.flowlab.meta)),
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

#[component]
pub(crate) fn Terminal() -> impl IntoView {
    let i18n = use_i18n();
    let overlay = use_overlay();
    let lines = RwSignal::new(Vec::<Line>::new());
    let draft = RwSignal::new(String::new());
    let input = NodeRef::<html::Input>::new();
    let screen = NodeRef::<html::Div>::new();

    Effect::new(move |_| {
        if overlay.is_open(Overlay::Terminal)
            && let Some(input) = input.get_untracked()
        {
            let _ = input.focus();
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
        >
            <div class="flex h-[min(520px,calc(100dvh-4rem))] flex-col overflow-hidden rounded-xl border bg-background">
                <div class="flex h-12 shrink-0 items-center justify-between bg-card px-5">
                    <p class="type-code text-muted-foreground">"daniel@portfolio"</p>
                    <button
                        type="button"
                        aria-label=move || t_string!(i18n, terminal.close)
                        on:click=move |_| overlay.close()
                        class="text-muted-foreground transition-colors hover:text-foreground"
                    >
                        <Icon name=IconName::X class="size-[18px]" />
                    </button>
                </div>
                <Separator />
                <div
                    node_ref=screen
                    on:click=move |_| {
                        if let Some(input) = input.get_untracked() {
                            let _ = input.focus();
                        }
                    }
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
        assert_eq!(lines(run("work", Locale::en)).len(), 4);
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
}
