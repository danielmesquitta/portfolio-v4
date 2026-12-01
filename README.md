# danielmesquitta.com, version 4

Daniel Mesquita's portfolio site: one long page in English, Portuguese, and Spanish, built with
[Leptos](https://leptos.dev) (Rust in the browser and on the server), [Axum](https://github.com/tokio-rs/axum),
[Rust/UI](https://leptos.rust-ui.com) components, and Tailwind CSS. The design comes from a
Penpot file; see `design/README.md`.

## Run it

```sh
make setup   # once: the WebAssembly target, cargo-leptos, and the Rust/UI CLI
make dev     # http://127.0.0.1:3000, rebuilds when a file changes
```

`make` lists every target.

## Check it

```sh
make check       # formatting, clippy, and the Rust tests in tests/
make e2e-setup   # once: the Chromium for the browser tests
make e2e         # builds the site, starts it, and runs the browser tests in e2e/
make ask-eval    # asks the real Ask AI model about 30 test questions (see "Ask AI")
```

The project needs no Node. The browser tests (`e2e/tests/site.rs`) use
[playwright-rs](https://github.com/padamson/playwright-rust), which downloads its own Playwright
driver on the first build. `tests/` holds the fast tests that need no server.

## Addresses

| Address                      | Page                                                       |
| ---------------------------- | ---------------------------------------------------------- |
| `/`                          | English. A browser that prefers Portuguese or Spanish goes to `/pt` or `/es`, and a visitor who picked a language before (a cookie) goes back to it. |
| `/en`                        | English, always. The language switch links here so it works without JavaScript. |
| `/pt`, `/es`                 | Portuguese, Spanish.                                       |
| `/api/…`                     | Server functions (the Ask AI endpoint).                    |
| anything else                | The 404 page, in the language of the `/pt` or `/es` prefix if there is one. |

## Where to change things

| To change                         | Edit                                                     |
| --------------------------------- | -------------------------------------------------------- |
| Any text, in any language         | `locales/en.json`, `locales/pt.json`, `locales/es.json`  |
| Links, images, posts, courses, technology names | `src/data.rs`                              |
| Colors, fonts, type sizes, motion | `style/tailwind.css`                                     |
| One section of the page           | `src/sections/`                                          |
| The overlays (⌘K menu, terminal, Ask AI, phone menu) | `src/overlays/`                       |
| What the Ask AI chat knows and its rules | `src/ask/knowledge.rs`, `knowledge/linkedin.pdf`  |

English is the source language: a key must exist in `en.json` first, and the code refers to
keys by name, so a wrong key does not compile. `tests/locales.rs` fails when Portuguese or
Spanish misses a key, keeps a `TODO`, or uses different `{{ … }}` names.

Fonts are files in `public/fonts/`. Update them with `make update-fonts`.

## Settings

| Variable            | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `GA_MEASUREMENT_ID` | Turns on Google Analytics with this id (`G-…`). Unset, the page loads no analytics. |
| `OPENAI_API_KEY`    | The key for the Ask AI chat. Unset, the chat answers that it is not connected. |
| `OPENAI_MODEL`      | The model that answers. Default: `gpt-6-luna`.                  |
| `OPENAI_REASONING_EFFORT` | `low`, `medium`, or `high`. Default: `medium`.            |
| `OPENAI_BASE_URL`   | Another server that speaks the OpenAI API. `make e2e` sets it to a local stand-in. |
| `CLIENT_IP_HEADER`  | The header where a proxy writes the visitor's address, such as `x-forwarded-for`. Set it behind a proxy, or all visitors share one question limit. |

On your machine, put these in a `.env` file (copy `.env.example`). Git ignores `.env`, and the
server reads it when it starts. A host sets them as real environment variables.

## Ask AI

A visitor opens the chat panel in three ways: the Ask AI button, the quick menu (⌘K or Ctrl+K),
and the phone menu. On desktop the button stays at the bottom right of the window. On a phone
it is in the navigation pill at the bottom.

The chat panel sends the conversation to the server function `ask` (`src/ask.rs`). The server
calls an OpenAI model and streams the answer back word by word.

**What the model knows.** One text with the rules and three sources, in the order of trust.
When two sources disagree, the model follows the one that comes first.

1. **LinkedIn:** `knowledge/linkedin.pdf`, built into the server. To update it, open your
   LinkedIn profile, click **More** → **Save to PDF**, replace the file, and commit.
2. **Resume:** the PDF that the Resume button links to (`RESUME_URL` in `src/data.rs`). The
   server downloads it when it starts and once a day.
3. **Website:** the English text in `locales/en.json` and the facts in `src/data.rs`.

**What it answers.** Only questions about Daniel's work and background. For any other
question the model answers the marker `OFF_TOPIC`, and the server shows a fixed sentence
instead. The rules are in `src/ask/knowledge.rs`.

**Limits.** One address may ask 20 questions in 10 minutes, and the whole site 300 a day
(`src/ask/limit.rs`). The counts live in memory, so a restart resets them. Also set a monthly
budget in the OpenAI dashboard.

**Privacy.** The server stores no question and writes none to the log. The request asks
OpenAI not to store it (`store: false`).

**Check the model.** `make check` and `make e2e` never call OpenAI. `make ask-eval` does: it
asks the real model the questions in `src/ask/eval.rs` and checks each answer. Run it after
you change the rules, the sources, or the model. When a question that should be blocked gets
an answer on the live site, add it to that list first.

## Not done yet

- **Content gaps**: see the end of `design/README.md`.
- **Hosting**: the site runs locally only. The old site stays live until a deployment plan.

## Notes

- Debug builds carry no debug info (`[profile.dev]` in `Cargo.toml`). Leptos views have very
  long type names, and with debug info the server binary cannot link.
- In debug builds the server log repeats "Reading hash on the server can lead to hydration
  errors." It comes from `leptos_i18n_router`, which copies the `#fragment` when it builds a
  redirect. A server never receives the fragment, so the warning is harmless.
