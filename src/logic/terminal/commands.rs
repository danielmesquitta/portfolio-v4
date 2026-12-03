//! What each terminal command prints.

use crate::i18n::{Locale, td_string};
use crate::logic::data::{EMAIL, GITHUB_URL, LINKEDIN_URL, STACK};

/// The commands, in the order `help` lists them.
const COMMANDS: [&str; 9] = [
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
}
