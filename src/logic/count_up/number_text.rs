//! Reads the number inside a display text and writes it at a part of its value.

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
