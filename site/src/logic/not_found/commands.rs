//! What each command of the terminal on the "not found" page does.
//!
//! This terminal has its own commands: most of them open a section of the
//! home page. The terminal overlay prints facts instead
//! (`src/logic/terminal/commands.rs`).

use crate::i18n::{Locale, td_string};
use crate::logic::not_found::listing::page_named;
use crate::logic::text::fold;

/// What a command does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Open the section of the home page with this id.
    GoTo(&'static str),
    /// Print the names of the pages, as links.
    List,
    /// Print these lines.
    Print(Vec<String>),
    /// Remove all lines.
    Clear,
    /// Close the terminal.
    Exit,
}

/// Runs one command.
///
/// Command names are English in every language. A page name counts in English
/// and in `locale`, and the output follows `locale`. Capital letters, accents,
/// and extra spaces do not matter.
pub(crate) fn run(input: &str, locale: Locale) -> Outcome {
    let typed = input.trim();
    let folded = fold(typed);
    let words: Vec<&str> = folded.split_whitespace().collect();
    match words.as_slice() {
        [] => Outcome::Print(Vec::new()),
        ["ls"] => Outcome::List,
        ["cat", "reason.txt"] => {
            Outcome::Print(vec![td_string!(locale, not_found.reason).to_string()])
        }
        ["help"] => {
            let page = td_string!(locale, not_found.help_page);
            Outcome::Print(vec![format!(
                "<{page}>  cd <{page}>  ls  cat reason.txt  help  clear  exit"
            )])
        }
        ["clear"] => Outcome::Clear,
        ["exit"] => Outcome::Exit,
        ["cd"] => Outcome::GoTo(HOME),
        ["cd", name @ ..] => {
            let name = name.join(" ");
            let target = cd_target(&name);
            if target.is_empty() || target == "~" {
                return Outcome::GoTo(HOME);
            }
            if let Some(id) = page_named(target, locale) {
                return Outcome::GoTo(id);
            }
            // The text after `cd`, as the visitor typed it.
            let argument = typed
                .split_once(char::is_whitespace)
                .map_or("", |(_, rest)| rest.trim());
            Outcome::Print(vec![format!(
                "{}: {argument}",
                td_string!(locale, not_found.error)
            )])
        }
        _ => match page_named(&words.join(" "), locale) {
            Some(id) => Outcome::GoTo(id),
            None => Outcome::Print(vec![td_string!(locale, terminal.unknown, command = typed)]),
        },
    }
}

/// The id of the top of the home page, where `cd` with no page goes, as in a
/// shell.
const HOME: &str = "top";

/// The page name in the argument of `cd`: `/work`, `./work`, `#work`, and
/// `work/` all mean `work`. The result is empty for `/`.
fn cd_target(argument: &str) -> &str {
    let argument = argument.strip_prefix("./").unwrap_or(argument);
    argument
        .trim_start_matches(['/', '#'])
        .trim_end_matches('/')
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
    fn a_page_name_opens_its_section() {
        assert_eq!(run("work", Locale::en), Outcome::GoTo("work"));
        assert_eq!(run("home", Locale::en), Outcome::GoTo("top"));
        assert_eq!(run("contact", Locale::en), Outcome::GoTo("contact"));
    }

    #[test]
    fn cd_with_a_page_name_opens_its_section() {
        assert_eq!(run("cd work", Locale::en), Outcome::GoTo("work"));
        assert_eq!(run("cd home", Locale::en), Outcome::GoTo("top"));
    }

    #[test]
    fn a_page_name_counts_in_english_and_in_the_language_of_the_page() {
        assert_eq!(run("trabalho", Locale::pt), Outcome::GoTo("work"));
        assert_eq!(run("cd work", Locale::pt), Outcome::GoTo("work"));
        assert_eq!(run("cd sobre mí", Locale::es), Outcome::GoTo("about"));
        assert_eq!(run("sobre mí", Locale::es), Outcome::GoTo("about"));
    }

    #[test]
    fn accents_capital_letters_and_extra_spaces_do_not_matter() {
        assert_eq!(
            run("  CD   Formacao ", Locale::pt),
            Outcome::GoTo("education")
        );
        assert_eq!(run("Início", Locale::pt), Outcome::GoTo("top"));
        assert_eq!(run("cd  sobre   mi", Locale::es), Outcome::GoTo("about"));
        assert_eq!(run(" LS ", Locale::en), Outcome::List);
    }

    #[test]
    fn cd_reads_a_page_name_written_as_a_path() {
        assert_eq!(run("cd /work", Locale::en), Outcome::GoTo("work"));
        assert_eq!(run("cd work/", Locale::en), Outcome::GoTo("work"));
        assert_eq!(run("cd ./work", Locale::en), Outcome::GoTo("work"));
        assert_eq!(run("cd #work", Locale::en), Outcome::GoTo("work"));
    }

    #[test]
    fn cd_without_a_page_opens_the_home_page() {
        assert_eq!(run("cd", Locale::en), Outcome::GoTo("top"));
        assert_eq!(run("cd ~", Locale::en), Outcome::GoTo("top"));
        assert_eq!(run("cd /", Locale::en), Outcome::GoTo("top"));
    }

    #[test]
    fn cd_to_an_unknown_page_names_it_as_it_was_typed() {
        assert_eq!(
            lines(run("cd  /Projects ", Locale::en)),
            ["cd: no such page: /Projects"]
        );
        assert_eq!(
            lines(run("cd nada", Locale::pt)),
            ["cd: página não encontrada: nada"]
        );
    }

    #[test]
    fn ls_lists_the_pages() {
        assert_eq!(run("ls", Locale::en), Outcome::List);
    }

    #[test]
    fn cat_prints_the_reason_in_the_language_of_the_page() {
        assert_eq!(
            lines(run("cat reason.txt", Locale::en)),
            ["The link is old, or the address has a typo."]
        );
        assert_eq!(
            lines(run("cat reason.txt", Locale::es)),
            ["El enlace es antiguo, o la dirección tiene un error."]
        );
    }

    #[test]
    fn help_lists_every_command() {
        assert_eq!(
            lines(run("help", Locale::en)),
            ["<page>  cd <page>  ls  cat reason.txt  help  clear  exit"]
        );
        assert_eq!(
            lines(run("help", Locale::pt)),
            ["<página>  cd <página>  ls  cat reason.txt  help  clear  exit"]
        );
    }

    #[test]
    fn an_unknown_command_names_itself() {
        assert_eq!(
            lines(run("Deploy now", Locale::en)),
            ["Command not found: Deploy now. Type \"help\" to list the commands."]
        );
        assert_eq!(
            lines(run("cat notes.txt", Locale::en)),
            ["Command not found: cat notes.txt. Type \"help\" to list the commands."]
        );
    }

    #[test]
    fn control_commands() {
        assert_eq!(run("clear", Locale::en), Outcome::Clear);
        assert_eq!(run("exit", Locale::en), Outcome::Exit);
        assert_eq!(run("   ", Locale::en), Outcome::Print(Vec::new()));
    }
}
