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

English is the source language: a key must exist in `en.json` first, and the code refers to
keys by name, so a wrong key does not compile. `tests/locales.rs` fails when Portuguese or
Spanish misses a key, keeps a `TODO`, or uses different `{{ … }}` names.

Fonts are files in `public/fonts/`. Update them with `make update-fonts`.

## Settings

| Variable            | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `GA_MEASUREMENT_ID` | Turns on Google Analytics with this id (`G-…`). Unset, the page loads no analytics. |

## Not done yet

- **Ask AI** has the panel and the endpoint (`src/ask.rs`), but no language model. It answers
  that the assistant is not connected yet.
- **Content gaps**: see the end of `design/README.md`.
- **Hosting**: the site runs locally only. The old site stays live until a deployment plan.

## Notes

- Debug builds carry no debug info (`[profile.dev]` in `Cargo.toml`). Leptos views have very
  long type names, and with debug info the server binary cannot link.
- In debug builds the server log repeats "Reading hash on the server can lead to hydration
  errors." It comes from `leptos_i18n_router`, which copies the `#fragment` when it builds a
  redirect. A server never receives the fragment, so the warning is harmless.
