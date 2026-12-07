# danielmesquitta.com

The source code of [danielmesquitta.com](https://danielmesquitta.com), Daniel Mesquita's
portfolio. It is one page in English, Portuguese, and Spanish. It has a ⌘K menu, a terminal,
and an Ask AI chat that answers questions about Daniel's work.

## Stack

- [Leptos](https://leptos.dev): Rust compiled to WebAssembly for the browser. At build time
  the same app writes every page as a static HTML file.
- [Rust/UI](https://leptos.rust-ui.com) components and Tailwind CSS.
- A [Penpot](https://penpot.app) file for the design. See `design/README.md`.
- [Cloudflare Workers](https://developers.cloudflare.com/workers/static-assets/) serves the
  files. One small Worker runs the Ask AI chat at `/api/ask`.
- An OpenAI model answers the Ask AI questions.
- Terraform for the setup on Cloudflare and GitHub, and GitHub Actions for CI.

## Run it

```sh
make setup   # once: installs the Rust tools the project needs
make dev     # http://127.0.0.1:3000, rebuilds when a file changes
```

`make setup` compiles `worker-build`, which needs the OpenSSL headers and `pkg-config`. On
Debian or Ubuntu: `sudo apt install libssl-dev pkg-config`.

`make dev` also starts the Ask AI Worker at http://127.0.0.1:8787. The Worker needs Node,
because Cloudflare's `wrangler` tool runs it. For answers from the real model, give it its
secrets once:

```sh
cp worker/.dev.vars.example worker/.dev.vars   # then fill in the values
```

Without that file, or without Node, the chat answers that it is not connected. The rest of
the site still works.

`make preview` builds the release site and runs it as Cloudflare would. `make help` lists
every target.

## Layout

```
site/      the pages                          crate portfolio-v4
worker/    the one Cloudflare Worker          crate site-worker
e2e/       browser tests                      crate e2e
lib/       code that the other crates use
  ask/     every Ask AI rule, no network      crate ask
infra/     the setup on Cloudflare and GitHub (Terraform)
design/    notes on the Penpot file
```

## Ask AI

**How it works.** The chat panel sends the conversation to `POST /api/ask`. The Worker calls
an OpenAI model and streams the answer back. The build writes the model's prompt to
`target/ask/prompt.txt`, and the Worker keeps a copy of it. So the Worker reads no PDF when
it answers, and a change to a source reaches the chat with the next deploy.

**What it knows.** The prompt holds the rules and three sources. When two sources disagree,
the model follows the one that comes first:

1. **LinkedIn:** `lib/ask/knowledge/linkedin.pdf`. To update it, open the LinkedIn profile,
   click **More** → **Save to PDF**, and replace the file.
2. **Resume:** `lib/ask/knowledge/resume.pdf`. To update it, replace the file. The Resume
   button opens another copy (`RESUME_URL` in `site/src/logic/data.rs`), so update that one
   too. `make check` fails when the build cannot read the new file.
3. **Website:** the English text in `site/locales/en.json` and the facts in
   `site/src/logic/data.rs`.

**What it answers.** Only questions about Daniel's work and background. For any other
question the model returns `OFF_TOPIC`, and the chat shows a fixed sentence. The rules are
in `lib/ask/src/prompt.rs`.

**Limits.** A visitor may ask 20 questions in 10 minutes, and the whole site 300 a day
(`lib/ask/src/limit.rs`). A visitor is one IPv4 address or one IPv6 /64 network. One Durable
Object (`worker/src/ask_ai/limiter.rs`) keeps the count for every visitor. If it does not
answer within 1 second, the chat says it is not available, and the question does not reach
OpenAI. Cloudflare's free plan also limits the Worker to 100,000 requests a day and 10 ms of
CPU time per request. Only `/api/ask` counts toward those limits.

**Privacy.** The Worker does not store or log any question, and it asks OpenAI not to store
it (`store: false`). The Durable Object holds no IP address. It holds a hash of it, made with
`ASK_LIMIT_SECRET`, and removes it after 10 minutes.

**Checking the model.** `make check` and `make e2e` never call OpenAI. `make ask-eval` asks
the real model the questions in `lib/ask/tests/eval.rs` and checks each answer. It costs
money. Run it after you change the rules, the sources, or the model.

## Tests

```sh
make check       # formatting, clippy, and the Rust tests
make coverage    # the Rust tests with line coverage; fails below 80%
make e2e-setup   # once: the Chromium for the browser tests
make e2e         # builds the site and runs the browser tests (needs Node)
make size        # after `make build`: the sizes of the WebAssembly, JS, and CSS files
```

GitHub Actions runs the checks on every pull request and push to `main`. When they pass on
`main`, it deploys the site. It also deploys on the 1st of each month, so the build date on
the pages stays current.

## Settings

`worker/.dev.vars.example` explains the settings of the Ask AI Worker, and
`infra/.env.example` explains the settings of a deploy.

## Hosting

`infra/README.md` explains the setup on Cloudflare and how a deploy works.
