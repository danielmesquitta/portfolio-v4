//! How long a browser may keep each site file.
//!
//! Cloudflare serves the files, and it reads the response headers for them
//! from a text file named `_headers` in the site folder. This module writes
//! the text of that file. Each rule is a path pattern, then the headers for
//! the files that match, each on a line that starts with two spaces.
//!
//! A file that no rule matches gets the default of Cloudflare: the browser
//! asks before each use. That is right for the pages, which change with every
//! release under the same address.

use std::fmt::Write as _;

use leptos::prelude::LeptosOptions;

/// A file that never changes under its name: a browser keeps it for a year
/// and does not ask the server again.
const FOREVER: &str = "public, max-age=31536000, immutable";

/// A file that may change under its name, such as an image that gets a better
/// version. A browser keeps it for a day. For the week after, it shows its
/// copy at once and asks the server in the background.
const ONE_DAY: &str = "public, max-age=86400, stale-while-revalidate=604800";

/// The browser asks the server before each use. The answer is a short "not
/// modified" when the file is the same.
const ALWAYS_ASK: &str = "no-cache";

/// How cargo-leptos named the files in `/pkg`: the WebAssembly, the JS, and
/// the CSS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PkgNames {
    /// The name holds a hash of the content, such as
    /// `portfolio-v4.<hash>.wasm`. A release build does this
    /// (`LEPTOS_HASH_FILES` in the `Makefile`).
    Hashed,
    /// The name is the same after every build. A debug build does this.
    Plain,
}

impl PkgNames {
    pub(crate) fn of(options: &LeptosOptions) -> Self {
        if options.hash_files {
            Self::Hashed
        } else {
            Self::Plain
        }
    }
}

/// True for an icon in the top folder of the site, such as `favicon.ico`.
/// Each one gets a rule of its own in [`headers_file`].
pub(crate) fn is_icon(file_name: &str) -> bool {
    const ICONS: [&str; 2] = [".png", ".ico"];
    ICONS.iter().any(|extension| file_name.ends_with(extension))
}

/// The text of the `_headers` file.
///
/// `names` says whether the files in `/pkg` have hashed names, which decides
/// how long a browser may keep them. `icons` are the names of the icon files
/// in the top folder of the site.
pub(crate) fn headers_file(names: PkgNames, icons: &[String]) -> String {
    let pkg = match names {
        PkgNames::Hashed => FOREVER,
        PkgNames::Plain => ALWAYS_ASK,
    };
    let mut rules = vec![
        ("/pkg/*".to_owned(), pkg),
        ("/fonts/*".to_owned(), ONE_DAY),
        ("/images/*".to_owned(), ONE_DAY),
    ];
    rules.extend(icons.iter().map(|icon| (format!("/{icon}"), ONE_DAY)));

    let mut text = String::new();
    for (pattern, policy) in rules {
        writeln!(text, "{pattern}\n  Cache-Control: {policy}").expect("a String takes any text");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `Cache-Control` value of the rule for `pattern`.
    fn policy<'a>(file: &'a str, pattern: &str) -> Option<&'a str> {
        let mut lines = file.lines();
        lines.find(|line| *line == pattern)?;
        lines.next()?.strip_prefix("  Cache-Control: ")
    }

    #[test]
    fn a_hashed_pkg_file_is_kept_for_a_year() {
        let file = headers_file(PkgNames::Hashed, &[]);
        assert_eq!(policy(&file, "/pkg/*"), Some(FOREVER));
    }

    #[test]
    fn a_plain_pkg_file_is_checked_before_each_use() {
        let file = headers_file(PkgNames::Plain, &[]);
        assert_eq!(policy(&file, "/pkg/*"), Some(ALWAYS_ASK));
    }

    #[test]
    fn fonts_images_and_icons_are_kept_for_a_day() {
        let icons = ["favicon.ico".to_owned(), "apple-touch-icon.png".to_owned()];
        let file = headers_file(PkgNames::Hashed, &icons);
        for pattern in [
            "/fonts/*",
            "/images/*",
            "/favicon.ico",
            "/apple-touch-icon.png",
        ] {
            assert_eq!(policy(&file, pattern), Some(ONE_DAY), "pattern {pattern}");
        }
    }

    #[test]
    fn pages_get_no_rule() {
        let file = headers_file(PkgNames::Hashed, &["favicon.ico".to_owned()]);
        let patterns: Vec<&str> = file.lines().filter(|line| line.starts_with('/')).collect();
        assert_eq!(
            patterns,
            ["/pkg/*", "/fonts/*", "/images/*", "/favicon.ico"]
        );
    }

    #[test]
    fn only_png_and_ico_files_are_icons() {
        assert!(is_icon("favicon.ico"));
        assert!(is_icon("android-chrome-192x192.png"));
        assert!(!is_icon("index.html"));
        assert!(!is_icon("_headers"));
    }

    #[test]
    fn the_leptos_options_choose_the_pkg_names() {
        let plain = LeptosOptions::builder().output_name("site").build();
        let hashed = LeptosOptions::builder()
            .output_name("site")
            .hash_files(true)
            .build();
        assert_eq!(PkgNames::of(&plain), PkgNames::Plain);
        assert_eq!(PkgNames::of(&hashed), PkgNames::Hashed);
    }
}
