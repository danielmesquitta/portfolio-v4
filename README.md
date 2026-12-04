# danielmesquitta.com, version 4

Daniel Mesquita's portfolio site: one long page in English, Portuguese, and Spanish, built with
[Leptos](https://leptos.dev) (Rust in the browser and on the server), [Axum](https://github.com/tokio-rs/axum),
[Rust/UI](https://leptos.rust-ui.com) components, and Tailwind CSS. The design comes from a
Penpot file; see `design/README.md`.

## Run it

```sh
make setup   # once: the WebAssembly target, cargo-leptos, the Rust/UI CLI, and cargo-llvm-cov
make dev     # http://127.0.0.1:3000, rebuilds when a file changes
```

`make` lists every target.

## Check it

```sh
make check       # formatting, clippy, and the Rust tests (needs Docker, see below)
make coverage    # the Rust tests again, with test coverage (needs Docker too)
make e2e-setup   # once: the Chromium for the browser tests
make e2e         # builds the site, starts it, and runs the browser tests in e2e/
make e2e-release # the same tests against the release build (slower to build)
make size        # after a release build: the sizes of the WebAssembly, JS, and CSS files
make ask-eval    # asks the real Ask AI model about 30 test questions (see "Ask AI")
```

The project needs no Node. The browser tests (`e2e/tests/site.rs`) use
[playwright-rs](https://github.com/padamson/playwright-rust), which downloads its own Playwright
driver on the first build. `tests/` holds the fast tests that need no server.

`make check` needs a running Docker. The tests of the Ask AI limits each start a Redis
container with [testcontainers](https://github.com/testcontainers/testcontainers-rs) and
remove it when they end (`src/server/ask/limit/redis.rs`).

GitHub Actions runs `make check`, `make coverage`, and `make e2e-release` on every pull request
to `main` and on every push to `main` (`.github/workflows/ci.yml`). It never calls OpenAI, so it
needs no key.
The summary of a run also shows the table of `make size`.

### Test coverage

`make coverage` runs the Rust tests with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and prints, for each file, how many
lines the tests ran. It fails when the total is below 80% (`COVERAGE_MIN` in the `Makefile`).
The full report, line by line, is `target/llvm-cov/html/index.html`. On GitHub, the summary of
a run shows the table, and the report is the `coverage-report` download.

Coverage counts only the code that unit tests can run. It leaves out the Leptos view code: the
pages, and everything in `src/sections/`, `src/overlays/`, and `src/components/`. The browser
tests check that code. `COVERAGE_IGNORE` in the `Makefile` holds the exact list.

The code that coverage counts has two folders:

- `src/logic/`: code that the server and the browser both use. Logic that belongs to one view
  goes in a folder with the name of that view, for example `src/logic/terminal/commands.rs`
  for `src/overlays/terminal.rs`. Put new logic of a view there, with its tests.
- `src/server/`: code that only the server runs, such as the Ask AI code. It compiles only
  with the `ssr` feature, so none of it reaches the browser.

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
| Links, images, posts, courses, technology names | `src/logic/data.rs`                        |
| Colors, fonts, type sizes, motion | `style/tailwind.css`                                     |
| One section of the page           | `src/sections/`                                          |
| The overlays (⌘K menu, terminal, Ask AI, phone menu) | `src/overlays/`                       |
| What the Ask AI chat knows and its rules | `src/server/ask/knowledge.rs`, `knowledge/linkedin.pdf`, `knowledge/resume.pdf` |

English is the source language: a key must exist in `en.json` first, and the code refers to
keys by name, so a wrong key does not compile. `tests/locales.rs` fails when Portuguese or
Spanish misses a key, keeps a `TODO`, or uses different `{{ … }}` names.

Fonts are files in `public/fonts/`. Update them with `make update-fonts`.

## Settings

| Variable            | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `GA_MEASUREMENT_ID` | Turns on Google Analytics with this id (`G-…`). Unset, the page loads no analytics. |
| `LEPTOS_HASH_FILES` | `true` for a release build, at build time and when the server runs. See "Load speed". The `make` targets set it. |
| `OPENAI_API_KEY`    | The key for the Ask AI chat. Unset, the chat answers that it is not connected. |
| `OPENAI_MODEL`      | The model that answers. Default: `gpt-6-luna`.                  |
| `OPENAI_REASONING_EFFORT` | `low`, `medium`, or `high`. Default: `medium`.            |
| `OPENAI_BASE_URL`   | Another server that speaks the OpenAI API. `make e2e` sets it to a local stand-in. |
| `CLIENT_IP_HEADER`  | The header where a proxy writes the visitor's address, such as `x-forwarded-for`. Set it behind a proxy, or all visitors share one question limit. |
| `REDIS_URL`         | A Redis store that counts the Ask AI questions for all servers, such as `rediss://default:password@host:6379`. Unset, each server counts in its own memory. |
| `ASK_LIMIT_SECRET`  | The secret key of the hash that hides visitor addresses in that store. Needed with `REDIS_URL`, and the same on all servers. Create one with `openssl rand -hex 32`. |

On your machine, put these in a `.env` file (copy `.env.example`). Git ignores `.env`, and the
server reads it when it starts. A host sets them as real environment variables.

## Ask AI

A visitor opens the chat panel in three ways: the Ask AI button, the quick menu (⌘K or Ctrl+K),
and the phone menu. On desktop the button stays at the bottom right of the window. On a phone
it is in the navigation pill at the bottom.

The chat panel sends the conversation to the server function `ask` (`src/logic/ask.rs`). The server
calls an OpenAI model and streams the answer back word by word.

**What the model knows.** One text with the rules and three sources, in the order of trust.
When two sources disagree, the model follows the one that comes first.

1. **LinkedIn:** `knowledge/linkedin.pdf`, built into the server. To update it, open your
   LinkedIn profile, click **More** → **Save to PDF**, replace the file, and commit.
2. **Resume:** `knowledge/resume.pdf`, built into the server. To update it, replace the file
   and commit. `make check` fails when the server cannot read the new file well. The Resume
   button opens another copy (`RESUME_URL` in `src/logic/data.rs`), so update that one too.
3. **Website:** the English text in `locales/en.json` and the facts in `src/logic/data.rs`.

**What it answers.** Only questions about Daniel's work and background. For any other
question the model answers the marker `OFF_TOPIC`, and the server shows a fixed sentence
instead. The rules are in `src/server/ask/knowledge.rs`.

**Limits.** One visitor may ask 20 questions in 10 minutes, and the whole site 300 a day
(`src/server/ask/limit.rs`). A visitor is one IPv4 address or one IPv6 /64 network. Also set a
monthly budget in the OpenAI dashboard.

The counts live in one of two places:

- **In memory**, when `REDIS_URL` is not set. A restart resets the counts, and two servers
  would each count alone. This is right for one server and for development.
- **In a Redis store**, when `REDIS_URL` is set. All servers share one count, and a restart
  keeps it. Use this when more than one server runs, or when the host stops and starts
  servers often. Any server that speaks the Redis protocol works, such as Valkey. Put the
  store in the same region as the servers: every question waits for one answer from it.

When the store does not answer in 1 second, the chat says that it is not available right
now, and the question does not reach OpenAI. The rest of the site does not use the store. A
wrong `REDIS_URL`, or one without `ASK_LIMIT_SECRET`, stops the server at the start.

To try the store on your machine, run `make redis-up` (it needs Docker, see `compose.yaml`)
and put `REDIS_URL=redis://127.0.0.1:6379` and any `ASK_LIMIT_SECRET` in `.env`.
`make redis-down` stops it.

**Privacy.** The server stores no question and writes none to the log. The request asks
OpenAI not to store it (`store: false`). The Redis store holds no address: the key of a
visitor is a hash of the address, made with `ASK_LIMIT_SECRET`, and it expires after 10
minutes.

**Check the model.** `make check` and `make e2e` never call OpenAI. `make ask-eval` does: it
asks the real model the questions in `src/server/ask/eval.rs` and checks each answer. Run it after
you change the rules, the sources, or the model. When a question that should be blocked gets
an answer on the live site, add it to that list first.

## Load speed

The browser downloads one WebAssembly file before the page becomes interactive, and that
file is most of the download. These parts keep the wait short:

- **Compressed files.** A release build writes a `.br` and a `.gz` file next to each site
  file (`--precompress`), and the server sends those. The server compresses each page itself
  (`src/server/http.rs`).
- **Files that the browser keeps.** A release build puts a hash of the content into each
  file name in `target/site/pkg`, such as `portfolio-v4.<hash>.wasm`. A new build has new
  names, so a browser keeps these files for a year. It keeps fonts and images for a day.
  The rules are in `src/server/http.rs`.
- **Overlays that load later.** The quick menu, the terminal, the Ask AI panel, and the
  phone menu are in a WebAssembly file of their own (`overlay_views` in
  `src/overlays/mod.rs`). The browser fetches it when it is idle after the page became
  interactive, or at once when a visitor opens an overlay before that.
- **Smaller images.** Each work card image has a 760 px and a 1140 px copy next to the
  1520 px file, and the browser picks one (`src/logic/cards/srcset.rs`). A new work image
  needs both copies, and a test fails without them.
- **Analytics last.** The Google Analytics code loads after the page, when the browser is
  idle (`analytics` in `src/app.rs`).

Two rules follow from this:

- **Build and run with `make`.** Every cargo-leptos command needs `--split`, and a release
  build also needs `--precompress` and `LEPTOS_HASH_FILES=true`. The `Makefile` passes them.
  A plain `cargo leptos watch` builds a page that never becomes interactive: its JS asks
  for a module that only `--split` creates, and the browser stops there.
- **A host needs two things for the hashed names.** The variable `LEPTOS_HASH_FILES=true`
  when the server runs, and the file `target/release/hash.txt` in the folder of the server
  binary. Without them the page links to file names that do not exist, and it never
  becomes interactive.

`make size` prints what a release build weighs. Run it after a change that adds code to the
page, and compare.

## Not done yet

- **Content gaps**: see the end of `design/README.md`.
- **Hosting**: the site runs locally only. The old site stays live until a deployment plan.

## Notes

- Debug builds carry no debug info (`[profile.dev]` in `Cargo.toml`). Leptos views have very
  long type names, and with debug info the server binary cannot link.
- In debug builds the server log repeats "Reading hash on the server can lead to hydration
  errors." It comes from `leptos_i18n_router`, which copies the `#fragment` when it builds a
  redirect. A server never receives the fragment, so the warning is harmless.
