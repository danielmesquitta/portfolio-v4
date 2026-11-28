//! Checks the translation files in `locales/`.
//!
//! `leptos_i18n` checks keys against English at compile time, but a key that
//! Portuguese or Spanish lacks is only a build warning, and the page then shows
//! English. These tests turn that into a failure.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

const LOCALES: [&str; 3] = ["en", "pt", "es"];

fn load(locale: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(format!("{locale}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not valid JSON: {error}", path.display()))
}

/// Every leaf of the file, as (dotted key, value).
fn leaves(value: &Value) -> Vec<(String, Value)> {
    fn walk(prefix: &str, value: &Value, out: &mut Vec<(String, Value)>) {
        match value {
            Value::Object(map) => {
                for (key, child) in map {
                    let path = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    walk(&path, child, out);
                }
            }
            leaf => out.push((prefix.to_string(), leaf.clone())),
        }
    }
    let mut out = Vec::new();
    walk("", value, &mut out);
    out
}

#[test]
fn every_language_has_the_same_keys() {
    let keys = |locale| -> BTreeSet<String> {
        leaves(&load(locale))
            .into_iter()
            .map(|(key, _)| key)
            .collect()
    };
    let english = keys("en");
    for locale in &LOCALES[1..] {
        let other = keys(locale);
        let missing: Vec<_> = english.difference(&other).collect();
        let extra: Vec<_> = other.difference(&english).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{locale}.json: missing keys {missing:?}, extra keys {extra:?}"
        );
    }
}

/// `null` is allowed outside English: it means "use the English text", for
/// words that are the same in every language, such as language names.
#[test]
fn no_value_is_empty_or_a_placeholder() {
    for locale in LOCALES {
        for (key, value) in leaves(&load(locale)) {
            match value {
                Value::String(text) => {
                    assert!(!text.trim().is_empty(), "{locale}.json: {key} is empty");
                    // Case matters: Portuguese "todos" is a normal word.
                    assert!(
                        !text.contains("TODO"),
                        "{locale}.json: {key} still has a placeholder: {text}"
                    );
                }
                Value::Null => assert_ne!(locale, "en", "en.json: {key} is null"),
                other => panic!("{locale}.json: {key} is not text: {other}"),
            }
        }
    }
}

/// A value with `{{ name }}` must use the same names in every language.
#[test]
fn interpolations_match_english() {
    let names = |text: &str| -> BTreeSet<String> {
        text.split("{{")
            .skip(1)
            .filter_map(|part| part.split_once("}}"))
            .map(|(name, _)| name.trim().to_string())
            .collect()
    };
    let english: Vec<_> = leaves(&load("en"));
    for locale in &LOCALES[1..] {
        let other = load(locale);
        for (key, value) in &english {
            let Value::String(english_text) = value else {
                continue;
            };
            let pointer = format!("/{}", key.replace('.', "/"));
            let Some(Value::String(text)) = other.pointer(&pointer) else {
                continue;
            };
            assert_eq!(
                names(text),
                names(english_text),
                "{locale}.json: {key} uses different {{{{ }}}} names"
            );
        }
    }
}
