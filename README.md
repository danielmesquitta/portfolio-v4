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
