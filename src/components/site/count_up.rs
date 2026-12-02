//! A number that counts up once when it scrolls into view.

use leptos::html;
use leptos::prelude::*;
use leptos_use::{
    UseRafFnOptions, use_element_visibility, use_media_query, use_raf_fn_with_options,
    utils::Pausable,
};

/// How long one count takes.
const DURATION_MS: f64 = 1_200.0;

/// A number inside display text, such as the "4,5" in "US$ 4,5 mi".
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumberText {
    prefix: String,
    value: f64,
    decimals: usize,
    decimal_separator: char,
    suffix: String,
}

impl NumberText {
    /// Finds the first number in `text`. Returns `None` when there is none, for
    /// example in "½", which then stays as it is.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let start = text.find(|c: char| c.is_ascii_digit())?;
        let rest = &text[start..];
        let mut end = 0;
        let mut separator = None;
        for (i, c) in rest.char_indices() {
            if c.is_ascii_digit() {
                end = i + 1;
            } else if (c == '.' || c == ',')
                && separator.is_none()
                && rest[i + 1..].starts_with(|d: char| d.is_ascii_digit())
            {
                separator = Some((i, c));
            } else {
                break;
            }
        }
        let number = &rest[..end];
        let (decimals, decimal_separator) = match separator {
            Some((i, c)) => (end - i - 1, c),
            None => (0, '.'),
        };
        let value = number.replace(',', ".").parse().ok()?;
        Some(Self {
            prefix: text[..start].to_string(),
            value,
            decimals,
            decimal_separator,
            suffix: rest[end..].to_string(),
        })
    }

    /// Writes the text with `fraction` (0.0 to 1.0) of the final value.
    pub(crate) fn at(&self, fraction: f64) -> String {
        let number = format!("{:.*}", self.decimals, self.value * fraction);
        let number = if self.decimal_separator == '.' {
            number
        } else {
            number.replace('.', &self.decimal_separator.to_string())
        };
        format!("{}{number}{}", self.prefix, self.suffix)
    }
}

/// Shows `value`. The first time it scrolls into view it counts from zero up
/// to the value, unless the reader asked for reduced motion.
///
/// The server renders the final value, so readers without JavaScript and search
/// engines always see the real number.
#[component]
pub(crate) fn CountUp(#[prop(into)] value: Signal<String>) -> impl IntoView {
    let node = NodeRef::<html::Span>::new();
    // While counting, this holds the text in between. `None` shows the value.
    let shown = RwSignal::new(None::<String>);
    let elapsed = StoredValue::new(0.0_f64);
    let started = StoredValue::new(false);
    let done = RwSignal::new(false);

    let visible = use_element_visibility(node);
    let reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");

    let Pausable { pause, resume, .. } = use_raf_fn_with_options(
        move |frame| {
            elapsed.update_value(|ms| *ms += frame.delta);
            let progress = (elapsed.get_value() / DURATION_MS).min(1.0);
            let eased = 1.0 - (1.0 - progress).powi(4);
            match NumberText::parse(&value.get_untracked()) {
                Some(number) if progress < 1.0 => shown.set(Some(number.at(eased))),
                _ => {
                    shown.set(None);
                    done.set(true);
                }
            }
        },
        UseRafFnOptions::default().immediate(false),
    );

    Effect::new(move |_| {
        if done.get() {
            pause();
        }
    });

    Effect::new(move |_| {
        if !visible.get() || started.get_value() {
            return;
        }
        started.set_value(true);
        if reduced_motion.get_untracked() {
            return;
        }
        if let Some(number) = NumberText::parse(&value.get_untracked()) {
            shown.set(Some(number.at(0.0)));
            resume();
        }
    });

    view! { <span node_ref=node>{move || shown.get().unwrap_or_else(|| value.get())}</span> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prefix_number_and_suffix() {
        let number = NumberText::parse("$4.97M").expect("has a number");
        assert_eq!(number.at(1.0), "$4.97M");
        assert_eq!(number.at(0.0), "$0.00M");
    }

    #[test]
    fn keeps_a_decimal_comma() {
        let number = NumberText::parse("US$ 4,97 mi").expect("has a number");
        assert_eq!(number.at(1.0), "US$ 4,97 mi");
        assert_eq!(number.at(0.4), "US$ 1,99 mi");
    }

    #[test]
    fn counts_whole_numbers() {
        let number = NumberText::parse("20%").expect("has a number");
        assert_eq!(number.at(0.5), "10%");
        let number = NumberText::parse("130M+").expect("has a number");
        assert_eq!(number.at(1.0), "130M+");
        assert_eq!(number.at(0.5), "65M+");
    }

    #[test]
    fn keeps_an_approximate_prefix() {
        let english = NumberText::parse("≈$5M").expect("has a number");
        assert_eq!(english.at(0.0), "≈$0M");
        assert_eq!(english.at(1.0), "≈$5M");
        let portuguese = NumberText::parse("≈US$ 5 mi").expect("has a number");
        assert_eq!(portuguese.at(0.0), "≈US$ 0 mi");
        assert_eq!(portuguese.at(1.0), "≈US$ 5 mi");
    }

    #[test]
    fn text_without_digits_has_no_number() {
        assert_eq!(NumberText::parse("½"), None);
    }
}
