//! Text helpers that several views use.

/// Lowercases text and drops accents, so "educacao" finds "Educação".
pub(crate) fn fold(text: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capital_letters_become_small() {
        assert_eq!(fold("Work"), "work");
    }

    #[test]
    fn accents_are_dropped() {
        assert_eq!(fold("Formação"), "formacao");
        assert_eq!(fold("Sobre mí"), "sobre mi");
        assert_eq!(fold("ÍNICIO ñ ü"), "inicio n u");
    }
}
