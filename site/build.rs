//! Generates the `i18n` module from the translation files in `locales/`.
//!
//! `leptos_i18n` checks every key at compile time, so this script must run
//! before the crate compiles. `src/translations.rs` includes the generated file.

use std::error::Error;
use std::path::PathBuf;

use leptos_i18n_build::{Config, ParseOptions, TranslationsInfos};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=Cargo.toml");

    let out_dir = std::env::var_os("OUT_DIR").ok_or("cargo did not set OUT_DIR")?;
    let i18n_mod_directory = PathBuf::from(out_dir).join("i18n");

    // English is the default: it has no URL prefix, and it fills any key that
    // Portuguese or Spanish lacks.
    // `interpolate_display` lets td_string! fill values into plain strings, which
    // the terminal and the quick menu need outside of a view.
    let options = ParseOptions::default().interpolate_display(true);
    let cfg = Config::new("en")?
        .add_locale("pt")?
        .add_locale("es")?
        .parse_options(options);
    let translations = TranslationsInfos::parse(cfg)?;

    translations.emit_diagnostics();
    translations.rerun_if_locales_changed();
    translations.generate_i18n_module(i18n_mod_directory)?;

    Ok(())
}
