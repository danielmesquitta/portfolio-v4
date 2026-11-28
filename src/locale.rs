//! Turns a `Locale` into URLs, names, dates, and numbers.

use crate::i18n::{Locale, td_string};

/// Every locale, in the order the language switches show them.
pub(crate) const ALL: [Locale; 3] = [Locale::en, Locale::pt, Locale::es];

/// The home page of a language. English, the default, has no prefix.
pub(crate) fn home_path(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "/",
        Locale::pt => "/pt",
        Locale::es => "/es",
    }
}

/// The locale named by the first segment of a path, such as `pt` in
/// `/pt/missing`. `None` when the path starts with no language.
pub(crate) fn from_path(path: &str) -> Option<Locale> {
    match path.trim_start_matches('/').split('/').next() {
        Some("en") => Some(Locale::en),
        Some("pt") => Some(Locale::pt),
        Some("es") => Some(Locale::es),
        _ => None,
    }
}

/// A link to one section of the home page, such as `/pt#work`.
pub(crate) fn section_href(locale: Locale, id: &str) -> String {
    format!("{}#{id}", home_path(locale))
}

/// The link of a language switch.
///
/// English links to `/en`, not `/`. A visit to `/` follows the language cookie,
/// so without JavaScript a link to `/` could never switch back to English.
/// With JavaScript the switch calls `set_locale`, which moves to `/`.
pub(crate) fn switch_href(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "/en",
        Locale::pt => "/pt",
        Locale::es => "/es",
    }
}

/// The language tag for `lang` and `hreflang` attributes.
pub(crate) fn tag(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "en",
        Locale::pt => "pt",
        Locale::es => "es",
    }
}

/// The two-letter code that the navigation shows.
pub(crate) fn short_code(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "EN",
        Locale::pt => "PT",
        Locale::es => "ES",
    }
}

/// The name of a language in that language, such as "Português".
pub(crate) fn own_name(locale: Locale) -> &'static str {
    match locale {
        Locale::en => td_string!(Locale::en, language.en),
        Locale::pt => td_string!(Locale::pt, language.pt),
        Locale::es => td_string!(Locale::es, language.es),
    }
}

/// The Open Graph locale tag, such as `pt_BR`.
pub(crate) fn og_locale(locale: Locale) -> &'static str {
    match locale {
        Locale::en => "en_US",
        Locale::pt => "pt_BR",
        Locale::es => "es_ES",
    }
}

/// How to write a month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MonthStyle {
    /// "April 2025"
    Long,
    /// "Apr 2025"
    Short,
}

/// Writes a month and year in the reader's language, such as "abril 2025".
pub(crate) fn month_year(locale: Locale, year: u16, month: u8, style: MonthStyle) -> String {
    let name = match (style, month) {
        (MonthStyle::Long, 1) => td_string!(locale, month.m01),
        (MonthStyle::Long, 2) => td_string!(locale, month.m02),
        (MonthStyle::Long, 3) => td_string!(locale, month.m03),
        (MonthStyle::Long, 4) => td_string!(locale, month.m04),
        (MonthStyle::Long, 5) => td_string!(locale, month.m05),
        (MonthStyle::Long, 6) => td_string!(locale, month.m06),
        (MonthStyle::Long, 7) => td_string!(locale, month.m07),
        (MonthStyle::Long, 8) => td_string!(locale, month.m08),
        (MonthStyle::Long, 9) => td_string!(locale, month.m09),
        (MonthStyle::Long, 10) => td_string!(locale, month.m10),
        (MonthStyle::Long, 11) => td_string!(locale, month.m11),
        (MonthStyle::Long, _) => td_string!(locale, month.m12),
        (MonthStyle::Short, 1) => td_string!(locale, month_short.m01),
        (MonthStyle::Short, 2) => td_string!(locale, month_short.m02),
        (MonthStyle::Short, 3) => td_string!(locale, month_short.m03),
        (MonthStyle::Short, 4) => td_string!(locale, month_short.m04),
        (MonthStyle::Short, 5) => td_string!(locale, month_short.m05),
        (MonthStyle::Short, 6) => td_string!(locale, month_short.m06),
        (MonthStyle::Short, 7) => td_string!(locale, month_short.m07),
        (MonthStyle::Short, 8) => td_string!(locale, month_short.m08),
        (MonthStyle::Short, 9) => td_string!(locale, month_short.m09),
        (MonthStyle::Short, 10) => td_string!(locale, month_short.m10),
        (MonthStyle::Short, 11) => td_string!(locale, month_short.m11),
        (MonthStyle::Short, _) => td_string!(locale, month_short.m12),
    };
    format!("{name} {year}")
}

/// Writes a whole number with the reader's group separator, such as "1,420".
pub(crate) fn group_digits(locale: Locale, value: u32) -> String {
    let separator = td_string!(locale, number.group_separator);
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_path_has_no_prefix_for_english() {
        assert_eq!(home_path(Locale::en), "/");
        assert_eq!(home_path(Locale::pt), "/pt");
        assert_eq!(section_href(Locale::en, "work"), "/#work");
        assert_eq!(section_href(Locale::es, "work"), "/es#work");
    }

    #[test]
    fn from_path_reads_the_first_segment() {
        assert_eq!(from_path("/pt/missing"), Some(Locale::pt));
        assert_eq!(from_path("/es"), Some(Locale::es));
        assert_eq!(from_path("/missing"), None);
        assert_eq!(from_path("/ptx"), None);
    }

    #[test]
    fn switch_to_english_uses_the_en_prefix() {
        assert_eq!(switch_href(Locale::en), "/en");
    }

    #[test]
    fn month_year_follows_the_language() {
        assert_eq!(
            month_year(Locale::en, 2025, 4, MonthStyle::Long),
            "April 2025"
        );
        assert_eq!(
            month_year(Locale::en, 2025, 4, MonthStyle::Short),
            "Apr 2025"
        );
        assert_eq!(
            month_year(Locale::pt, 2025, 4, MonthStyle::Long),
            "abril 2025"
        );
        assert_eq!(
            month_year(Locale::es, 2026, 9, MonthStyle::Short),
            "sept 2026"
        );
    }

    #[test]
    fn group_digits_uses_the_language_separator() {
        assert_eq!(group_digits(Locale::en, 1_420), "1,420");
        assert_eq!(group_digits(Locale::pt, 1_420), "1.420");
        assert_eq!(group_digits(Locale::en, 83), "83");
        assert_eq!(group_digits(Locale::en, 1_234_567), "1,234,567");
    }
}
