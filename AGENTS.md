# Agent instructions

## Design and frontend

- Before you change the design or the frontend of this site, load and follow the
  `penpot-design` skill. This covers the code under `site/`, the `design/` folder, and the
  Penpot file. Do this even for a small change, and even when the request does not mention
  Penpot. The skill says when a change may skip Penpot.

## Repo layout and where code belongs

- Four workspace crates: `site/` (`portfolio-v4`), `worker/` (`site-worker` for `/api/*`),
  `lib/ask/` (`ask`, pure Ask AI logic with no network), and `e2e/` (Playwright tests).
- The site is exported to static HTML for Cloudflare (`site/src/server/export.rs`). Pages
  cannot depend on per-request HTTP state; browser-only boot logic lives in `BOOT_SCRIPT`
  (`site/src/app.rs`).
- Put testable logic for a view in `site/src/logic/<view>/` with unit tests, and build-time
  or dev-server-only code in `site/src/server/` (behind the `ssr` feature). `make coverage`
  enforces 80% line coverage across `site/src/logic/`, `site/src/server/`, and `lib/ask/src/`,
  and excludes view files (`sections/`, `overlays/`, `components/`) and `worker/`.

## Where to change things

| To change                                            | Edit                                                                   |
| ---------------------------------------------------- | ---------------------------------------------------------------------- |
| Any text, in any language                            | `site/locales/en.json`, `site/locales/pt.json`, `site/locales/es.json` |
| Links, images, posts, courses, technology names      | `site/src/logic/data.rs`                                               |
| Colors, fonts, type sizes, motion                    | `site/style/tailwind.css`                                              |
| One section of the page                              | `site/src/sections/`                                                   |
| The overlays (⌘K menu, terminal, Ask AI, phone menu) | `site/src/overlays/`                                                   |
| The rules of the Ask AI chat, and its two PDFs       | `lib/ask/src/prompt.rs`, `lib/ask/knowledge/`                          |
| What the Ask AI chat knows from the website          | `site/src/server/prompt.rs`                                            |
| The Ask AI limits, and the request to the model      | `lib/ask/src/limit.rs`, `lib/ask/src/openai.rs`                        |
| A new address under `/api`                           | a new folder in `worker/src/`, and a new arm in `worker/src/lib.rs`    |
| The Worker settings, local and on Cloudflare         | `worker/wrangler.jsonc`                                                |
| The setup on Cloudflare and GitHub                   | `infra/`                                                               |

## Addresses

- `/`: English. `BOOT_SCRIPT` sends a browser that prefers Portuguese or Spanish to `/pt` or
  `/es`, and a visitor who picked a language before (a cookie) back to it. Without
  JavaScript the visitor stays on English. `make dev` also redirects on the server.
- `/en`: English, always. The language switch links here, so it works without JavaScript.
- `/pt`, `/es`: Portuguese and Spanish.
- `/api/ask`: the Ask AI Worker, the only address that runs code.
- Anything else: the 404 page, in the language of the `/pt` or `/es` prefix if there is one.

## Build and test commands

- Use `Makefile` targets instead of raw `cargo` or `cargo leptos` commands (`make help`
  lists all targets):
  - Plain `cargo test` and `cargo clippy` check only `site/` (`default-members = ["site"]`)
    and miss the `ssr` + `hydrate` (`wasm32-unknown-unknown`) split and the other 3 crates.
  - Plain `cargo leptos watch` or `build` omits `--split`, producing a page that never
    becomes interactive. Always use `make dev`, `make serve`, `make build`, or `make preview`.
- Never run `make deploy` unless explicitly asked.
- Never run `make ask-eval` unless explicitly asked: it calls the real OpenAI API and costs
  money.

## Rust and lint rules

- Load `rust-best-practices` when writing or changing Rust code, and `rust-review` when
  reviewing it.
- CI runs clippy with `-D warnings` and strict workspace rules (`Cargo.toml`, `clippy.toml`):
  - No `bool` function parameters (`max-fn-params-bools = 0`); use an enum or separate methods.
  - No `.unwrap()` outside tests; return errors or use `.expect("why this cannot fail")`.
  - Use `#[expect(..., reason = "...")]` instead of `#[allow(...)]`.
  - No `as` casts (`From`/`TryFrom` instead), no wildcard imports, and no `dbg!`/`todo!`.
  - Document public items, errors, and panics, and derive `Debug` on public types.

## Content, assets, and Worker invariants

- **Translations (`site/locales/{en,pt,es}.json`):** `en.json` is the source language. Update
  all three files together; `site/tests/locales.rs` fails on missing/extra keys, `TODO`, or
  mismatched `{{ ... }}` placeholders.
- **Work images (`site/public/images/`):** Every work card image needs `-760.webp` and
  `-1140.webp` copies next to the 1520 px file (`site/src/logic/cards/srcset.rs` tests this).
- **Rust/UI components:** Add components with `make add NAME="..."`. It can overwrite custom
  edits in `site/src/components/ui/{button,badge,kbd}.rs` (see `design/README.md`).
- **Ask AI prompt and Worker:** Release builds of `worker/` fail if `target/ask/prompt.txt`
  does not exist (`make prompt` or `make build`). Keep Worker CPU time under Cloudflare's
  10 ms free-plan limit (do not parse PDFs or heavy data at request time). Never log or store
  visitor questions or raw IP addresses (`store: false`, hash IPs with `ASK_LIMIT_SECRET`).
- **Managed and secret files:** Do not hand-edit `site/style/tw-animate.css` (use
  `make update-tw-animate`) or `site/public/fonts/` (use `make update-fonts`). Never commit
  `worker/.dev.vars`.

## Browser tests (`e2e/`)

- **No JavaScript in the tests.** Do not call `evaluate`, `evaluate_all`,
  `wait_for_function`, `add_init_script`, `add_script_tag`, or `add_style_tag`. Use
  Playwright's own API instead.
- **Layout:** each area of the site has a module in `e2e/tests/site/` (one test binary).
  Shared steps go in `e2e/src/` (`ui.rs`, `rect.rs`), with docs, like any library code.
- **Prove a new check can fail:** break the page on purpose once (for example a wide
  element added with a temporary `add_style_tag`), see the test fail, then remove it. Never
  commit that code.
- `make e2e` serves the site on port 3000. If another server uses that port, the tests run
  against it and fail: stop that server first.

## Verification before finishing

- Always run `make check` (`fmt-check`, clippy on all crates/targets, and Rust tests).
- Run `make coverage` when you change `site/src/logic/`, `site/src/server/`, or `lib/ask/src/`.
- Run `make e2e` when you change UI, routing, or `worker/` (needs Node for `wrangler`).
- Run `make size` after `make build` if a change may grow the WASM, JS, or CSS bundle.

## Reference docs

- Stack and layout: `README.md`
- Hosting, deploys, and Terraform: `infra/README.md`
- Settings: `worker/.dev.vars.example` and `infra/.env.example`
- Penpot boards, tokens, browser differences, Rust/UI overrides, and motion: `design/README.md`
