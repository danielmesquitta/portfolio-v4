# danielmesquitta.com, version 4

Daniel Mesquita's portfolio site: one long page in English, Portuguese, and Spanish, built with
[Leptos](https://leptos.dev) (Rust in the browser and at build time),
[Rust/UI](https://leptos.rust-ui.com) components, and Tailwind CSS. The design comes from a
Penpot file; see `design/README.md`.

[Cloudflare](https://developers.cloudflare.com/workers/static-assets/) hosts it. The build
writes every page as an HTML file, and Cloudflare serves the files. Only the Ask AI chat runs
code for a request, in a small Cloudflare Worker. See "How it is built" and "Hosting".

## Run it

```sh
make setup   # once: the WebAssembly target, cargo-leptos, the Rust/UI CLI, cargo-llvm-cov, worker-build
make dev     # http://127.0.0.1:3000, rebuilds when a file changes
```

`make setup` compiles `worker-build`, which needs the OpenSSL headers and `pkg-config`. On
Debian or Ubuntu: `sudo apt install libssl-dev pkg-config`.

`make dev` starts two programs, and Ctrl+C stops both (`worker/dev.sh`):

- The dev server, at http://127.0.0.1:3000.
- The Ask AI Worker, at http://127.0.0.1:8787. Its lines in the terminal start with
  `[worker]`. It needs Node, because `wrangler` (Cloudflare's tool) runs it.

For answers from the real model, give the Worker its secrets once:

```sh
cp worker/.dev.vars.example worker/.dev.vars   # then fill in the values
```

Without that file, or without Node, the chat answers that it is not connected, and the rest
of the site works.

`make preview` builds the release site and runs it as Cloudflare would, at
http://127.0.0.1:3000. `make` lists every target.

## How it is built

Each top-level folder has one job:

```
site/      the pages                          crate portfolio-v4
worker/    the one Cloudflare Worker          crate site-worker
e2e/       browser tests                      crate e2e
lib/       code that the other crates use
  ask/     every Ask AI rule, no network      crate ask
infra/     the setup on Cloudflare and GitHub (Terraform)
design/    notes on the Penpot file
```

The root holds only what all crates share: the workspace `Cargo.toml` (members, lints,
build profiles), the `Makefile`, and the settings of the Rust tools.

| Folder | What it is |
| ------ | ---------- |
| `site/` | The Leptos app. It compiles twice: to WebAssembly for the browser, and to a binary. The binary is the dev server of `make dev`, and with `export` it writes the pages as HTML files (`site/src/server/export.rs`). It never runs on a host. |
| `worker/` | The Cloudflare Worker, with its settings in `worker/wrangler.jsonc`. `worker/src/lib.rs` sends each address under `/api` to its endpoint, and each endpoint has a folder: `worker/src/ask_ai/` answers `POST /api/ask`. A new endpoint is a new folder next to it. |
| `lib/ask/` | The Ask AI rules that need no network: the checks of a conversation, the limits, the request to OpenAI, the reader of its answer, and the prompt with its two PDFs. Plain `cargo test` runs its tests. The site and the Worker both use it. |
| `e2e/` | The browser tests, and the script that serves the site for them. |
| `infra/` | The Terraform files. `infra/site/` publishes the Worker, its files, and its secrets on each deploy. `infra/account/` is the setup that a deploy needs. See "Hosting". |

`site/` holds five folders: `site/src/` (the code), `site/style/` (the CSS), `site/public/`
(files that the build copies as they are), `site/locales/` (the text in three languages), and
`site/tests/`.

`make build` does three things:

1. `cargo leptos build` writes the WebAssembly, the JS, the CSS, and the files of
   `site/public/` to `target/site`.
2. `portfolio-v4 export` adds one HTML file for each page, a `_headers` file (how long a
   browser may keep each file), and `.assetsignore` (files that Cloudflare must not publish).
3. The same binary writes the prompt of the Ask AI model to `target/ask/prompt.txt`. The
   build of the Worker copies it into the Worker.

A page file cannot depend on the request, because no code runs when Cloudflare serves it. A
small script at the top of each page does the two things that need the browser
(`BOOT_SCRIPT` in `site/src/app.rs`): at `/` it sends a visitor to their language, and it picks the
shortcut hint (⌘K or Ctrl K). The date on a page is the date of its build, so CI deploys again
on the 1st day of each month.

## Check it

```sh
make check       # formatting, clippy, and the Rust tests
make coverage    # the Rust tests again, with test coverage
make e2e-setup   # once: the Chromium for the browser tests
make e2e         # builds the site, serves it with wrangler, and runs the browser tests in e2e/
make e2e-release # the same tests against the release build (slower to build)
make size        # after a release build: the sizes of the WebAssembly, JS, and CSS files
make ask-eval    # asks the real Ask AI model about 30 test questions (see "Ask AI")
```

`make check` and `make coverage` need only Rust. The targets that run `wrangler` need Node:
`worker-dev`, `preview`, `e2e`, `e2e-release`, `bundle`, and `deploy`. `make dev` uses Node
when the machine has it. `npx` downloads the exact version
that the `Makefile` names, so the project has no `package.json`. Three targets need
[Terraform](https://developer.hashicorp.com/terraform/install): `deploy`, `infra-plan`, and
`infra-apply`. A fourth, `make infra-check`, checks the Terraform files.

The browser tests (`e2e/tests/site.rs`) use
[playwright-rs](https://github.com/padamson/playwright-rust), which downloads its own Playwright
driver on the first build. They run against `wrangler dev` (`e2e/run.sh`): the same files, the
same Worker, and the same runtime as on Cloudflare. `site/tests/` holds the fast tests that need
none of that.

GitHub Actions runs `make check`, `make coverage`, and `make e2e-release` on every pull request
to `main` and on every push to `main` (`.github/workflows/ci.yml`). The checks never call
OpenAI, so they need no key.
The summary of a run also shows the table of `make size`.

### Test coverage

`make coverage` runs the Rust tests with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and prints, for each file, how many
lines the tests ran. It fails when the total is below 80% (`COVERAGE_MIN` in the `Makefile`).
The full report, line by line, is `target/llvm-cov/html/index.html`. On GitHub, the summary of
a run shows the table, and the report is the `coverage-report` download.

Coverage counts only the code that unit tests can run. It leaves out the Leptos view code: the
pages, and everything in `site/src/sections/`, `site/src/overlays/`, and
`site/src/components/`. The browser tests check that code. `COVERAGE_IGNORE` in the `Makefile`
holds the exact list.

The code that coverage counts has three folders:

- `site/src/logic/`: code that the binary and the browser both use. Logic that belongs to one
  view goes in a folder with the name of that view, for example
  `site/src/logic/terminal/commands.rs` for `site/src/overlays/terminal.rs`. Put new logic of
  a view there, with its tests.
- `site/src/server/`: code that only the binary runs, such as the export. It compiles only
  with the `ssr` feature, so none of it reaches the browser.
- `lib/ask/src/`: the Ask AI rules.

The Worker in `worker/` is not counted. It only connects `lib/ask/` to Cloudflare, and the
browser tests check it.

## Addresses

| Address                      | Page                                                       |
| ---------------------------- | ---------------------------------------------------------- |
| `/`                          | English. A browser that prefers Portuguese or Spanish goes to `/pt` or `/es`, and a visitor who picked a language before (a cookie) goes back to it. |
| `/en`                        | English, always. The language switch links here so it works without JavaScript. |
| `/pt`, `/es`                 | Portuguese, Spanish.                                       |
| `/api/ask`                   | The Ask AI Worker. It is the only address that runs code.  |
| anything else                | The 404 page, in the language of the `/pt` or `/es` prefix if there is one. |

The redirect at `/` happens in the browser (`BOOT_SCRIPT` in `site/src/app.rs`), before the page is
drawn. A browser without JavaScript stays on the English page and uses the language switch.

## Where to change things

| To change                         | Edit                                                     |
| --------------------------------- | -------------------------------------------------------- |
| Any text, in any language         | `site/locales/en.json`, `site/locales/pt.json`, `site/locales/es.json`  |
| Links, images, posts, courses, technology names | `site/src/logic/data.rs`                        |
| Colors, fonts, type sizes, motion | `site/style/tailwind.css`                                     |
| One section of the page           | `site/src/sections/`                                          |
| The overlays (⌘K menu, terminal, Ask AI, phone menu) | `site/src/overlays/`                       |
| The rules of the Ask AI chat, and its two PDFs | `lib/ask/src/prompt.rs`, `lib/ask/knowledge/` |
| What the Ask AI chat knows from the website | `site/src/server/prompt.rs`               |
| The Ask AI limits, and the request to the model | `lib/ask/src/limit.rs`, `lib/ask/src/openai.rs` |
| A new address under `/api`        | a new folder in `worker/src/`, and a new arm in `worker/src/lib.rs` |
| The settings of the Worker, on your machine and on Cloudflare | `worker/wrangler.jsonc`      |
| The setup on Cloudflare and GitHub | `infra/`                                                |

English is the source language: a key must exist in `en.json` first, and the code refers to
keys by name, so a wrong key does not compile. `site/tests/locales.rs` fails when Portuguese or
Spanish misses a key, keeps a `TODO`, or uses different `{{ … }}` names.

Fonts are files in `site/public/fonts/`. Update them with `make update-fonts`.

## Settings

The build of the site reads these from the environment:

| Variable            | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `GA_MEASUREMENT_ID` | Turns on Google Analytics with this id (`G-…`). Unset, the pages load no analytics. The build writes it into the pages, so set it for `make build` or `make deploy`. |
| `LEPTOS_HASH_FILES` | `true` for a release build. See "Load speed". The `make` targets set it. |
| `ASK_WORKER_URL`    | Where the dev server of `make dev` sends the Ask AI questions. Default: `http://127.0.0.1:8787`, where `make dev` starts the Worker. |

The Ask AI Worker reads these:

| Name                | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `OPENAI_API_KEY`    | Secret. The key for the Ask AI chat. Unset, the chat answers that it is not connected. |
| `ASK_LIMIT_SECRET`  | Secret. The key of the hash that hides visitor addresses in the store that counts the questions. Without it the chat says that it is not available. Create one with `openssl rand -hex 32`. Terraform creates the one of the deployed Worker. |
| `OPENAI_MODEL`      | The model that answers. Default: `gpt-6-luna`.                  |
| `OPENAI_REASONING_EFFORT` | `low`, `medium`, or `high`. Default: `low`.               |
| `OPENAI_BASE_URL`   | Another server that speaks the OpenAI API. `make e2e` sets it to a local stand-in. |

On your machine, put them in `worker/.dev.vars` (copy `worker/.dev.vars.example`). Git ignores
that file. On Cloudflare, Terraform sets the two secrets (see "Hosting"), and the others
are in `vars` of `worker/wrangler.jsonc`.

## Ask AI

A visitor opens the chat panel in three ways: the Ask AI button, the quick menu (⌘K or Ctrl+K),
and the phone menu. On desktop the button stays at the bottom right of the window. On a phone
it is in the navigation pill at the bottom.

The chat panel sends the conversation to `POST /api/ask` (the server function `ask` in
`site/src/logic/ask.rs` names the address and the format). The Worker in `worker/` answers: it
calls an OpenAI model and streams the answer back word by word. With `make dev`, the dev
server passes each question on to a Worker on the same machine (`site/src/server/ask.rs`).

**What the model knows.** One text with the rules and three sources, in the order of trust.
When two sources disagree, the model follows the one that comes first.

1. **LinkedIn:** `lib/ask/knowledge/linkedin.pdf`. To update it, open your
   LinkedIn profile, click **More** → **Save to PDF**, replace the file, and commit.
2. **Resume:** `lib/ask/knowledge/resume.pdf`. To update it, replace the file
   and commit. `make check` fails when the build cannot read the new file well. The Resume
   button opens another copy (`RESUME_URL` in `site/src/logic/data.rs`), so update that one too.
3. **Website:** the English text in `site/locales/en.json` and the facts in `site/src/logic/data.rs`.

The build puts the rules and the three sources into one text and writes it to
`target/ask/prompt.txt` (`make prompt`). `lib/ask/src/prompt.rs` holds the rules and reads the
PDFs, and `site/src/server/prompt.rs` adds the text of the website. The Worker holds a copy of that file, so it reads no PDF when it runs. A
change to a source reaches the chat with the next deploy.

**What it answers.** Only questions about Daniel's work and background. For any other
question the model answers the marker `OFF_TOPIC`, and the Worker shows a fixed sentence
instead. The rules are in `lib/ask/src/prompt.rs`.

**Limits.** One visitor may ask 20 questions in 10 minutes, and the whole site 300 a day
(`lib/ask/src/limit.rs`). A visitor is one IPv4 address or one IPv6 /64 network. Also set a
monthly budget in the OpenAI dashboard.

The counts live in a Durable Object (`worker/src/ask_ai/limiter.rs`). That is a small program with
its own storage, which Cloudflare runs in one place. Every copy of the Worker in the world
asks the same object, so all visitors share one count, and a new deploy keeps it. The object
handles one question at a time, so a question counts against both limits or against neither.

When the object does not answer in 1 second, the chat says that it is not available right
now, and the question does not reach OpenAI. The rest of the site does not use the object.

Cloudflare's free plan has limits of its own: 100,000 Worker requests a day, and 10 ms of
CPU time for each request. Only `/api/ask` counts, because the pages and files never start
the Worker. Past the daily limit, the chat shows its error sentence until the next day (UTC),
and the pages still work.

**Privacy.** The Worker stores no question and writes none to the log. The request asks
OpenAI not to store it (`store: false`). The Durable Object holds no address: the key of a
visitor is a hash of the address, made with `ASK_LIMIT_SECRET`, and the object removes it
after the 10 minutes end.

**Check the model.** `make check` and `make e2e` never call OpenAI. `make ask-eval` does: it
asks the real model the questions in `lib/ask/tests/eval.rs` and checks each answer. It reads
the key from `worker/.dev.vars`, and the prompt from `target/ask/prompt.txt`, which it writes
first. Run it after
you change the rules, the sources, or the model. When a question that should be blocked gets
an answer on the live site, add it to that list first.

## Load speed

The browser downloads one WebAssembly file before the page becomes interactive, and that
file is most of the download. These parts keep the wait short:

- **Compressed files.** Cloudflare compresses each page and file that it sends. A release
  build also writes a `.br` and a `.gz` file next to each site file (`--precompress`), but
  only `make size` reads those: Cloudflare does not publish them.
- **Files that the browser keeps.** A release build puts a hash of the content into each
  file name in `target/site/pkg`, such as `portfolio-v4.<hash>.wasm`. A new build has new
  names, so a browser keeps these files for a year. It keeps fonts and images for a day, and
  it asks for a page before each use. The rules are in `site/src/server/headers.rs`, and the
  export writes them to `target/site/_headers`.
- **Overlays that load later.** The quick menu, the terminal, the Ask AI panel, and the
  phone menu are in a WebAssembly file of their own (`overlay_views` in
  `site/src/overlays/mod.rs`). The browser fetches it when it is idle after the page became
  interactive, or at once when a visitor opens an overlay before that.
- **Smaller images.** Each work card image has a 760 px and a 1140 px copy next to the
  1520 px file, and the browser picks one (`site/src/logic/cards/srcset.rs`). A new work image
  needs both copies, and a test fails without them.
- **Analytics last.** The Google Analytics code loads after the page, when the browser is
  idle (`analytics` in `site/src/app.rs`).

Two rules follow from this:

- **Build and run with `make`.** Every cargo-leptos command needs `--split`, and a release
  build also needs `--precompress` and `LEPTOS_HASH_FILES=true`. The `Makefile` passes them.
  A plain `cargo leptos watch` builds a page that never becomes interactive: its JS asks
  for a module that only `--split` creates, and the browser stops there.
- **Export with `make` too.** The export needs `LEPTOS_HASH_FILES=true` again, and the file
  `target/release/hash.txt` next to the binary, to link the pages to the hashed names.
  Without them the pages link to file names that do not exist. `make build` does both.

`make size` prints what a release build weighs. Run it after a change that adds code to the
page, and compare.

## Hosting

The site runs on Cloudflare Workers with static assets: the files of `target/site`, and the
Worker for `/api/ask`. Cloudflare's free plan serves the files without a request limit; see
"Ask AI" for the limits of the Worker.

[Terraform](https://developer.hashicorp.com/terraform) sets everything up and publishes the
site. Its files are in `infra/`, in two folders:

| Folder | What it holds | Who applies it |
| ------ | ------------- | -------------- |
| `infra/account/` | The token that CI deploys with, the GitHub secrets and variables that CI reads, the secret `ASK_LIMIT_SECRET`, and the bucket of the Terraform state. | You, with `make infra-apply`, after a change in that folder. |
| `infra/site/` | The Worker, one version of it (code, files, settings, and the two secrets), and the deployment that makes the version live. | `make deploy`, on your machine and in CI. |

CI only ever applies `infra/site/`. So its token can publish the Worker and open the state
bucket, and it cannot create tokens or write GitHub secrets.

**One file holds the settings of the Worker**: `worker/wrangler.jsonc`. wrangler reads it for
`make dev`, `make preview`, and the browser tests, and `infra/site/main.tf` reads the same
values for production. Terraform reads plain JSON only, so it removes the comment lines
first: keep each comment in that file on a line of its own.

**The state.** Terraform records what it created in a state file. The state holds secrets in
plain text (the OpenAI key, the token of CI, and `ASK_LIMIT_SECRET`), so it lives in a
private R2 bucket (Cloudflare's object storage), `portfolio-v4-tfstate`, and never in git.

**How a deploy works.** `make deploy` runs three steps:

1. `make build` writes the release site to `target/site`.
2. `make bundle` writes what Cloudflare gets to `target/deploy`: the code of the Worker, as
   `wrangler deploy --dry-run` bundles it, and the files of the site without the `.br` and
   `.gz` copies.
3. `infra/tf.sh site apply` uploads a new version and makes it live. When nothing changed,
   Terraform does nothing.

The deploy job of `.github/workflows/ci.yml` runs `make deploy` when the four checks pass on
`main`, on the 1st day of each month, and when you start a run by hand. The monthly run
keeps the dates on the pages correct.

**Set it up once.** You need Terraform, Node, and the GitHub CLI with a login
(`gh auth login`).

1. In the Cloudflare dashboard, turn on R2. It asks for a payment method. The state is a few
   kilobytes, and the first 10 GB are free.
2. Create an API token for the setup: **My Profile** → **API Tokens** → **Create Custom
   Token**, with the account permissions "Workers Scripts: Edit", "Workers R2 Storage: Edit",
   and "Account API Tokens: Edit".
3. Copy `infra/.env.example` to `infra/.env` and fill in the values. Git ignores that file.
4. Create the state bucket. Terraform cannot create the bucket that holds its own state, so
   this one command is by hand. `make infra-apply` then takes the bucket over.

   ```sh
   cd worker && npx wrangler r2 bucket create portfolio-v4-tfstate
   ```

5. Run `make infra-apply`, and then `make deploy`. Terraform shows each change and asks
   before it makes it. The site then answers at `portfolio-v4.<your subdomain>.workers.dev`.

Only on a new Cloudflare account, the first `make deploy` needs one more step. The Worker
counts the Ask AI questions in a Durable Object, and Cloudflare creates the class of that
object with a "migration". A version cannot bind the class and create it in one step. So for
the first deploy only:

1. In `infra/site/main.tf`, remove the `durable_object_namespace` binding and add
   `migrations = { new_tag = "v1", new_sqlite_classes = ["AskLimiter"] }` to the version.
   Run `make deploy`.
2. Undo that change and run `make deploy` again.

On this account the class exists already. A later change to the classes needs the same two
steps, with a new tag.

**Check a deploy.** With the `workers.dev` address in place of `<site>`:

```sh
curl -sI -H 'Accept-Encoding: br' https://<site>/pkg/<a file>.wasm   # content-encoding: br, and one year in cache-control
curl -si https://<site>/pt/nada | head -1                            # 404
cd worker && npx wrangler tail --format json                         # the log of the Worker, live
```

Ask a few questions in the chat while `wrangler tail` runs. Each event should name the CPU
time of its request (`cpuTime`, in milliseconds), which must stay under 10 ms on the free
plan. The page of the Worker in the Cloudflare dashboard shows the same number under
"Metrics".

**Move the domain (not done yet).** `danielmesquitta.com` still points to the old site. To
move it:

1. Add the domain to Cloudflare and copy its DNS records there, in `infra/account/`
   (`cloudflare_zone` and `cloudflare_dns_record`). The setup token then also needs the zone
   permissions "Zone: Edit" and "DNS: Edit".
2. At the registrar, change the name servers to the two that Cloudflare names.
3. Connect the domain to the Worker in `infra/site/main.tf`
   (`cloudflare_workers_custom_domain`), and deploy.
4. When the new site answers at the domain, remove the old one.

## Not done yet

- **Content gaps**: see the end of `design/README.md`.
- **The domain**: see "Move the domain" above.
- **CPU time of the Worker**: not measured on Cloudflare yet. See "Check a deploy".

## Notes

- Debug builds carry no debug info (`[profile.dev]` in the root `Cargo.toml`). Leptos views have very
  long type names, and with debug info the binary cannot link.
- In debug builds the log of the dev server repeats "Reading hash on the server can lead to
  hydration errors." It comes from `leptos_i18n_router`, which copies the `#fragment` when it
  builds a redirect. A server never receives the fragment, so the warning is harmless.
- `make dev` still redirects at `/` on the server, from the cookie or the `Accept-Language`
  header, before the script in the page runs. The result is the same as on Cloudflare.
- The Worker copies the format that Leptos uses for a server function: JSON in, a stream of
  text out. An update of Leptos could change it. The browser test of the chat would then fail.
