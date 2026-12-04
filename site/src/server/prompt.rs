//! The site's part of the Ask AI prompt, and the file that holds the prompt.
//!
//! The model reads three sources. Two are PDFs in the `ask` crate. The third
//! is this website: the English text in `locales/en.json` and the facts in
//! `src/logic/data.rs`. This module turns both into text, and
//! `ask::prompt::build` puts the rules and the sources together.
//!
//! [`write_prompt`] writes the result to a file outside of the site folder.
//! The build of the Worker copies that file (`worker/build.rs`).

use std::error::Error;
use std::fmt;
use std::path::PathBuf;

use ask::prompt::{PromptError, Site};
use serde_json::{Map, Value};

use crate::i18n::{Locale, td_string};
use crate::logic::data::{
    COURSES, Course, EMAIL, FLOWLAB_STACK, GITHUB_URL, LINKEDIN_POSTS_URL, LINKEDIN_URL,
    MOSS_STACK, POSTS, Post, REDDIT_STACK, RESUME_URL, SITE_URL, STACK, SWORD_STACK, Tag,
};
use crate::logic::today::Today;

/// The English text of the page.
const SITE_COPY: &str = include_str!("../../locales/en.json");

/// The top-level keys of `locales/en.json` that hold page content. The other
/// keys are labels of the interface, such as the menu, and tell nothing about
/// Daniel.
const CONTENT_KEYS: [&str; 8] = [
    "hero",
    "belief",
    "about",
    "work",
    "principles",
    "education",
    "writing",
    "contact",
];

/// Where the prompt goes when `ASK_PROMPT_FILE` is not set. `worker/build.rs`
/// reads the same file.
const DEFAULT_PROMPT_FILE: &str = "target/ask/prompt.txt";

/// Why the prompt file could not be written.
#[derive(Debug)]
pub struct WritePromptError(Problem);

#[derive(Debug)]
enum Problem {
    /// A PDF of the `ask` crate could not be used.
    Prompt(PromptError),
    /// The file or its folder could not be written.
    File {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for WritePromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Problem::Prompt(error) => write!(f, "the Ask AI prompt: {error}"),
            Problem::File { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl Error for WritePromptError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0 {
            Problem::Prompt(error) => Some(error),
            Problem::File { source, .. } => Some(source),
        }
    }
}

/// Builds the prompt of the Ask AI model and writes it to a file. Returns the
/// path of the file: `ASK_PROMPT_FILE`, or `target/ask/prompt.txt`.
///
/// # Errors
///
/// Returns an error when a PDF of the `ask` crate cannot be used, or the file
/// cannot be written.
pub fn write_prompt() -> Result<PathBuf, WritePromptError> {
    let text = prompt().map_err(|error| WritePromptError(Problem::Prompt(error)))?;
    let file = std::env::var_os("ASK_PROMPT_FILE")
        .map_or_else(|| PathBuf::from(DEFAULT_PROMPT_FILE), PathBuf::from);
    let file_error = |source| {
        WritePromptError(Problem::File {
            path: file.clone(),
            source,
        })
    };
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).map_err(file_error)?;
    }
    std::fs::write(&file, text).map_err(file_error)?;
    Ok(file)
}

/// The whole prompt: the rules, the two PDFs, and this website.
fn prompt() -> Result<String, PromptError> {
    ask::prompt::build(&Site {
        email: EMAIL,
        copy: &site_copy(),
        facts: &site_facts(),
    })
}

/// The content sections of `locales/en.json`, as JSON.
///
/// # Panics
///
/// Panics when `locales/en.json` is not a JSON object. `build.rs` parses the
/// same file, so the build fails before this can happen.
fn site_copy() -> String {
    let all: Map<String, Value> =
        serde_json::from_str(SITE_COPY).expect("locales/en.json is a JSON object");
    let mut content: Map<String, Value> = all
        .into_iter()
        .filter(|(key, _)| CONTENT_KEYS.contains(&key.as_str()))
        .collect();
    // The tagline has a slot for the years of experience. Fill it, so the
    // model reads the number and not the slot.
    let years = Today::now().years_of_experience();
    if let Some(hero) = content.get_mut("hero").and_then(Value::as_object_mut) {
        let tagline = td_string!(Locale::en, hero.tagline, years = years);
        hero.insert("tagline".to_owned(), Value::String(tagline));
    }
    serde_json::to_string_pretty(&content).expect("a JSON object of text always serializes")
}

/// The facts of `src/logic/data.rs` as text: links, technologies, courses, and posts.
fn site_facts() -> String {
    let mut lines = vec![
        format!("Website: {SITE_URL}"),
        format!(
            "How the website was built: {}",
            td_string!(Locale::en, footer.built_with)
        ),
        format!("Email: {EMAIL}"),
        format!("GitHub: {GITHUB_URL}"),
        format!("LinkedIn: {LINKEDIN_URL}"),
        format!("All LinkedIn posts: {LINKEDIN_POSTS_URL}"),
        format!("Resume (PDF): {RESUME_URL}"),
        format!("Stack: {}", STACK.join(", ")),
        format!("Stack at Reddit: {}", REDDIT_STACK.join(", ")),
        format!("Stack at Sword Health: {}", SWORD_STACK.join(", ")),
        format!("Stack at Moss Earth: {}", MOSS_STACK.join(", ")),
        format!("Stack at Flow Lab: {}", FLOWLAB_STACK.join(", ")),
        String::new(),
        "Courses, newest first:".to_owned(),
    ];
    lines.extend(COURSES.iter().map(course_line));
    lines.push(String::new());
    lines.push("LinkedIn posts, most liked first:".to_owned());
    lines.extend(POSTS.iter().map(post_line));
    lines.join("\n")
}

fn course_line(course: &Course) -> String {
    let Course {
        school,
        title,
        year,
        month,
        certificate,
        tags,
        ..
    } = course;
    let topics: Vec<&str> = tags.iter().copied().map(tag_name).collect();
    format!(
        "- \"{title}\" at {school}, finished {year}-{month:02}. Topics: {}. Certificate: {certificate}",
        topics.join(", ")
    )
}

fn post_line(post: &Post) -> String {
    let Post {
        title,
        url,
        likes,
        comments,
        year,
        month,
        ..
    } = post;
    format!("- \"{title}\" ({year}-{month:02}): {likes} likes, {comments} comments. {url}")
}

fn tag_name(tag: Tag) -> &'static str {
    match tag {
        Tag::Tech(name) => name,
        Tag::RelationalDatabases => td_string!(Locale::en, education.relational_databases),
        Tag::Microservices => td_string!(Locale::en, education.microservices),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_site_copy_keeps_content_and_drops_the_interface() {
        let copy = site_copy();
        assert!(copy.contains("Software Engineer at Reddit"));
        assert!(copy.contains("Release in small steps."));
        for label in ["Quick menu", "Command not found", "Skip to the content"] {
            assert!(
                !copy.contains(label),
                "interface text {label:?} in the copy"
            );
        }
    }

    #[test]
    fn the_site_copy_states_the_years_of_experience() {
        let copy = site_copy();
        let years = Today::now().years_of_experience();
        assert!(copy.contains(&format!("For {years}+ years")));
        assert!(!copy.contains("{{ years }}"), "the slot reached the prompt");
    }

    #[test]
    fn the_site_facts_list_every_course_and_post() {
        let facts = site_facts();
        for course in COURSES {
            assert!(facts.contains(course.title), "no course {}", course.title);
        }
        for post in POSTS {
            assert!(facts.contains(post.url), "no post {}", post.title);
        }
        assert!(facts.contains("Topics: SQL, PostgreSQL, Relational databases."));
        assert!(facts.contains("Built with Rust, Leptos, and Axum."));
    }

    /// Fails when a new resume PDF lacks Daniel's email address, which means
    /// that the PDF library broke its words apart.
    #[test]
    fn the_prompt_holds_both_pdfs_and_the_website() {
        let prompt = prompt().expect("both PDFs of the ask crate are usable");
        let position = |words: &str| {
            prompt
                .find(words)
                .unwrap_or_else(|| panic!("no {words:?} in the prompt"))
        };
        assert!(prompt.contains("Reddit, Inc."), "no LinkedIn text");
        assert!(prompt.contains("100K+ downloads"), "no resume text");
        assert!(prompt.contains(EMAIL), "no email address");
        assert!(position("# Source 3: Website") < position("Software Engineer at Reddit"));
        assert!(position("Software Engineer at Reddit") < position("LinkedIn posts, most liked"));
    }

    #[test]
    fn a_prompt_file_that_cannot_be_written_is_an_error_with_its_path() {
        let error = WritePromptError(Problem::File {
            path: PathBuf::from("target/ask/prompt.txt"),
            source: std::io::Error::other("the disk is full"),
        });
        assert_eq!(error.to_string(), "target/ask/prompt.txt: the disk is full");
        assert!(error.source().is_some(), "the cause is kept");
    }
}
