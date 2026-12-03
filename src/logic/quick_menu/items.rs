//! The items of the quick menu and the search that filters them.

use crate::components::site::icon::IconName;
use crate::i18n::{Locale, td_string};
use crate::logic::locale;

/// What an item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    GoTo(&'static str),
    CopyEmail,
    OpenResume,
    OpenTerminal,
    AskAi,
    SwitchTo(Locale),
}

/// The two groups of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    GoTo,
    Actions,
}

/// One entry of the quick menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) action: Action,
    pub(crate) group: Group,
    pub(crate) icon: IconName,
    pub(crate) label: &'static str,
}

/// All items, labelled in `locale`. The language items offer the two other
/// languages.
pub(crate) fn items(locale: Locale) -> Vec<Item> {
    let go_to = |id, icon, label| Item {
        action: Action::GoTo(id),
        group: Group::GoTo,
        icon,
        label,
    };
    let act = |action, icon, label| Item {
        action,
        group: Group::Actions,
        icon,
        label,
    };
    let mut items = vec![
        go_to("top", IconName::House, td_string!(locale, nav.home)),
        go_to("about", IconName::User, td_string!(locale, nav.about)),
        go_to("work", IconName::Briefcase, td_string!(locale, nav.work)),
        go_to(
            "education",
            IconName::Clock,
            td_string!(locale, nav.education),
        ),
        go_to("writing", IconName::Pen, td_string!(locale, nav.writing)),
        go_to("contact", IconName::Mail, td_string!(locale, nav.contact)),
        act(
            Action::CopyEmail,
            IconName::Copy,
            td_string!(locale, quick_menu.copy_email),
        ),
        act(
            Action::OpenResume,
            IconName::FileText,
            td_string!(locale, quick_menu.download_resume),
        ),
        act(
            Action::OpenTerminal,
            IconName::Terminal,
            td_string!(locale, quick_menu.open_terminal),
        ),
        act(
            Action::AskAi,
            IconName::MessageCircle,
            td_string!(locale, quick_menu.ask_ai),
        ),
    ];
    for target in locale::ALL.into_iter().filter(|other| *other != locale) {
        let label = match target {
            Locale::en => td_string!(locale, quick_menu.switch_to_en),
            Locale::pt => td_string!(locale, quick_menu.switch_to_pt),
            Locale::es => td_string!(locale, quick_menu.switch_to_es),
        };
        items.push(act(Action::SwitchTo(target), IconName::Globe, label));
    }
    items
}

/// Lowercases text and drops accents, so "educacao" finds "Educação".
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// The items whose label contains `query`, in their original order.
pub(crate) fn filter(items: &[Item], query: &str) -> Vec<Item> {
    let query = fold(query.trim());
    items
        .iter()
        .filter(|item| query.is_empty() || fold(item.label).contains(&query))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(items: &[Item]) -> Vec<&'static str> {
        items.iter().map(|item| item.label).collect()
    }

    #[test]
    fn offers_the_two_other_languages() {
        let actions: Vec<_> = items(Locale::pt)
            .into_iter()
            .map(|item| item.action)
            .collect();
        assert!(
            actions.contains(&Action::SwitchTo(Locale::en)),
            "English is offered"
        );
        assert!(
            actions.contains(&Action::SwitchTo(Locale::es)),
            "Spanish is offered"
        );
        assert!(
            !actions.contains(&Action::SwitchTo(Locale::pt)),
            "the current one is not"
        );
    }

    #[test]
    fn an_empty_query_keeps_every_item() {
        let all = items(Locale::en);
        assert_eq!(filter(&all, "  "), all);
    }

    #[test]
    fn the_hint_words_find_items() {
        let all = items(Locale::en);
        assert_eq!(labels(&filter(&all, "work")), ["Work"]);
        assert_eq!(labels(&filter(&all, "EMAIL")), ["Copy email address"]);
    }

    #[test]
    fn accents_do_not_matter() {
        let all = items(Locale::pt);
        assert_eq!(labels(&filter(&all, "formacao")), ["Formação"]);
        assert_eq!(labels(&filter(&all, "trabalho")), ["Trabalho"]);
    }

    #[test]
    fn a_query_without_matches_is_empty() {
        assert_eq!(filter(&items(Locale::en), "kubernetes"), Vec::<Item>::new());
    }
}
