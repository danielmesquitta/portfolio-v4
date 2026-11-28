//! Generates the `i18n` module from the translation files in `locales/`.
//!
//! `leptos_i18n` checks every key at compile time, so this script must run
//! before the crate compiles. `src/translations.rs` includes the generated file.

use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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

    // The footer shows the year of the build. Both builds (server and browser)
    // read it from here, so their HTML always matches.
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    println!(
        "cargo::rustc-env=BUILD_YEAR={}",
        year_from_unix_days(seconds / 86_400)
    );

    Ok(())
}

/// Converts days since 1970-01-01 to a calendar year (proleptic Gregorian).
///
/// From Howard Hinnant's `civil_from_days` algorithm, reduced to the year.
fn year_from_unix_days(days: u64) -> u64 {
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153; // 0 = March … 11 = February
    let year = year_of_era + era * 400;
    // January and February belong to the next calendar year in this scheme.
    if month_index >= 10 { year + 1 } else { year }
}
