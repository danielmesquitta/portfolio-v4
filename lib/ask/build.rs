//! Copies the fixed answers of the Ask AI chat out of `site/locales/*.json`.
//!
//! The Worker answers some questions with a fixed sentence, such as "you asked
//! many questions". It cannot use the `i18n` module of the site crate, so this
//! script writes those sentences into a Rust file. `src/text.rs` includes it.

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The languages, in the order of `Language` in `src/lib.rs`.
const LOCALES: [&str; 3] = ["en", "pt", "es"];

/// The keys under `ask_ai`, in the order of `Fixed` in `src/text.rs`.
const KEYS: [&str; 7] = [
    "too_long",
    "not_connected",
    "rate_limited",
    "daily_limit",
    "unavailable",
    "off_topic",
    "error",
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    let manifest_dir =
        std::env::var_os("CARGO_MANIFEST_DIR").ok_or("cargo did not set CARGO_MANIFEST_DIR")?;
    let locales_dir = Path::new(&manifest_dir).join("../../site/locales");

    let mut files = Vec::new();
    for locale in LOCALES {
        let path = locales_dir.join(format!("{locale}.json"));
        println!("cargo::rerun-if-changed={}", path.display());
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let json: Value = serde_json::from_str(&text)
            .map_err(|error| format!("{} is not valid JSON: {error}", path.display()))?;
        files.push(json);
    }

    // One row for each key, one column for each language.
    let mut code = String::from("pub(crate) const TEXTS: [[&str; 3]; 7] = [\n");
    for key in KEYS {
        // English is the source language: it must have every key, and it
        // fills a key that another language lacks.
        let english = files[0]["ask_ai"][key]
            .as_str()
            .ok_or_else(|| format!("site/locales/en.json has no text at ask_ai.{key}"))?;
        code.push_str("    [");
        for file in &files {
            let text = file["ask_ai"][key].as_str().unwrap_or(english);
            write!(code, "{text:?}, ")?;
        }
        code.push_str("],\n");
    }
    code.push_str("];\n");

    let out_dir = std::env::var_os("OUT_DIR").ok_or("cargo did not set OUT_DIR")?;
    std::fs::write(PathBuf::from(out_dir).join("fixed_texts.rs"), code)?;
    Ok(())
}
