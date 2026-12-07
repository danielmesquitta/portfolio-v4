//! The pages that the `ls` line of the terminal lists.

use crate::i18n::{Locale, td_string};
use crate::logic::text::fold;

/// One name in the list: the id of a home page section and the name to print.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub(crate) id: &'static str,
    pub(crate) name: String,
}

/// The sections of the home page, in the order of the navigation.
///
/// The names are the navigation labels in `locale`, in lowercase, as a
/// terminal prints file names.
pub(crate) fn listed_pages(locale: Locale) -> [Listed; 6] {
    let page = |id, label: &str| Listed {
        id,
        name: label.to_lowercase(),
    };
    [
        page("top", td_string!(locale, nav.home)),
        page("about", td_string!(locale, nav.about)),
        page("work", td_string!(locale, nav.work)),
        page("education", td_string!(locale, nav.education)),
        page("writing", td_string!(locale, nav.writing)),
        page("contact", td_string!(locale, nav.contact)),
    ]
}

/// The id of the section that `text` names, if any.
///
/// A name counts in English and in `locale`, with or without accents and
/// capital letters: on the Portuguese page, "work", "Trabalho", and
/// "formacao" all name a section.
pub(crate) fn page_named(text: &str, locale: Locale) -> Option<&'static str> {
    let text = fold(text);
    [Locale::en, locale]
        .into_iter()
        .flat_map(listed_pages)
        .find(|page| fold(&page.name) == text)
        .map(|page| page.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_finds_its_section_in_english_and_in_the_language_of_the_page() {
        assert_eq!(page_named("work", Locale::en), Some("work"));
        assert_eq!(page_named("home", Locale::en), Some("top"));
        assert_eq!(page_named("work", Locale::pt), Some("work"));
        assert_eq!(page_named("trabalho", Locale::pt), Some("work"));
        assert_eq!(page_named("sobre mí", Locale::es), Some("about"));
    }

    #[test]
    fn accents_and_capital_letters_do_not_matter() {
        assert_eq!(page_named("Formacao", Locale::pt), Some("education"));
        assert_eq!(page_named("INÍCIO", Locale::pt), Some("top"));
        assert_eq!(page_named("sobre mi", Locale::es), Some("about"));
    }

    #[test]
    fn a_name_from_another_language_or_an_unknown_name_finds_nothing() {
        assert_eq!(page_named("trabalho", Locale::en), None);
        assert_eq!(page_named("projects", Locale::en), None);
        assert_eq!(page_named("", Locale::en), None);
    }

    fn names(locale: Locale) -> Vec<String> {
        listed_pages(locale)
            .into_iter()
            .map(|page| page.name)
            .collect()
    }

    #[test]
    fn the_list_has_every_section_in_the_order_of_the_navigation() {
        let ids = listed_pages(Locale::en).map(|page| page.id);
        assert_eq!(
            ids,
            ["top", "about", "work", "education", "writing", "contact"]
        );
    }

    #[test]
    fn the_names_are_lowercase_and_follow_the_language() {
        assert_eq!(
            names(Locale::en),
            ["home", "about", "work", "education", "writing", "contact"]
        );
        assert_eq!(names(Locale::pt)[0], "início");
        assert_eq!(names(Locale::es)[1], "sobre mí");
    }
}
