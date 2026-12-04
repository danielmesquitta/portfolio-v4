//! Copies the Ask AI prompt into the build.
//!
//! The prompt is one long text: the rules and what the model knows about
//! Daniel. The site binary writes it (`make prompt`, `make build`): it reads
//! the PDFs of the `ask` crate and adds the text of the page. The
//! Worker cannot do that when it runs: reading a PDF takes more CPU time than
//! Cloudflare allows for one request. So the prompt becomes a part of the
//! Worker here, at build time.
//!
//! Without the prompt file, a debug build uses a placeholder, so `make lint`
//! needs no prompt first. A release build fails: a deployed Worker without
//! the prompt would answer nothing useful.

use std::error::Error;
use std::path::{Path, PathBuf};

/// Where `make prompt` writes the prompt, from this folder.
const DEFAULT_PROMPT_FILE: &str = "../target/ask/prompt.txt";

const PLACEHOLDER: &str = "There is no prompt in this build. Reply with exactly OFF_TOPIC.";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=ASK_PROMPT_FILE");

    let manifest_dir =
        std::env::var_os("CARGO_MANIFEST_DIR").ok_or("cargo did not set CARGO_MANIFEST_DIR")?;
    let source = match std::env::var_os("ASK_PROMPT_FILE") {
        Some(path) => PathBuf::from(path),
        None => Path::new(&manifest_dir).join(DEFAULT_PROMPT_FILE),
    };
    println!("cargo::rerun-if-changed={}", source.display());

    let release = std::env::var("PROFILE").is_ok_and(|profile| profile == "release");
    let prompt = match std::fs::read_to_string(&source) {
        Ok(prompt) if !prompt.trim().is_empty() => prompt,
        _ if release => {
            return Err(format!(
                "no Ask AI prompt at {}: run `make prompt` before a release build of the Worker",
                source.display()
            )
            .into());
        }
        _ => {
            println!(
                "cargo::warning=no Ask AI prompt at {}, so this build uses a placeholder",
                source.display()
            );
            PLACEHOLDER.to_owned()
        }
    };

    let out_dir = std::env::var_os("OUT_DIR").ok_or("cargo did not set OUT_DIR")?;
    std::fs::write(PathBuf::from(out_dir).join("prompt.txt"), prompt)?;
    Ok(())
}
