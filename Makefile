# Developer tasks. Run `make` or `make help` to list them.

.DEFAULT_GOAL := help

# npm version of tw-animate-css to download: "latest" or an exact version, such as 1.4.0.
TW_ANIMATE_VERSION ?= latest
TW_ANIMATE_FILE := site/style/tw-animate.css

.PHONY: help
help: ## List the available targets
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "}; {printf "  %-20s %s\n", $$1, $$2}'

# ---------------------------------------------------------------------------
# Setup

# worker-build compiles the Cloudflare Worker in worker/ to WebAssembly. Keep
# its version the same as the `worker` crate in worker/Cargo.toml.
WORKER_BUILD_VERSION := 0.9.0

.PHONY: setup
setup: ## Install the tools this project needs (WASM target, cargo-leptos, ui, cargo-llvm-cov, worker-build)
	rustup target add wasm32-unknown-unknown
	cargo install --locked cargo-leptos
	cargo install --locked ui-cli
	cargo install --locked cargo-llvm-cov
	cargo install --locked worker-build@$(WORKER_BUILD_VERSION)

# CI uses this target: it installs its other tools as prebuilt binaries.
.PHONY: setup-worker
setup-worker: ## Install only worker-build, the tool that compiles the Worker
	cargo install --locked worker-build@$(WORKER_BUILD_VERSION)

# ---------------------------------------------------------------------------
# Run and build

# The site crate is in site/, and its package name is portfolio-v4. cargo-leptos
# finds it from the workspace root, so every `cargo leptos` command runs here.
# A plain cargo command for the site names the package with $(SITE).
SITE := --package portfolio-v4

# Every cargo-leptos command passes --split. The overlays are a lazy function
# (`overlay_views` in site/src/overlays/mod.rs), and --split moves their code out of
# the main WebAssembly file into a file of its own. A build without the flag
# gives a page that never becomes interactive: its JS asks for a module that
# only --split creates. cargo-leptos reads this setting from the command line
# only, so it cannot live in site/Cargo.toml.
SPLIT := --split

# A release build is what Cloudflare serves. On top of --split:
# - LEPTOS_HASH_FILES=true puts a hash of the content into each file name in
#   target/site/pkg, such as portfolio-v4.<hash>.wasm, and writes the hashes to
#   target/release/hash.txt. A new build has new names, so a browser may keep
#   these files for a year (site/src/server/headers.rs). The export needs the same
#   variable, and hash.txt next to the binary, to link to those names.
# - --precompress writes a .br and a .gz file next to each site file. Only
#   `make size` reads them: Cloudflare compresses the files it serves itself,
#   and the export tells it not to publish the copies.
# Debug builds keep the plain names, so `make dev` reloads as usual.
RELEASE_ENV := LEPTOS_HASH_FILES=true
RELEASE_FLAGS := --release --precompress $(SPLIT)

# cargo-leptos passes the settings of [package.metadata.leptos] in
# site/Cargo.toml to the binary when it starts it. An export starts the binary by hand, so
# these two repeat those settings.
SITE_ENV := LEPTOS_OUTPUT_NAME=portfolio-v4 LEPTOS_SITE_ROOT=target/site

# wrangler is Cloudflare's tool: it runs the site on this machine as Cloudflare
# would, and it bundles the code of the Worker for a deploy. It is a Node
# program, so these targets need Node: worker-dev, preview, e2e, e2e-release,
# bundle, and deploy. `make dev` uses Node when the machine has it. Nothing
# else does. npx downloads this exact version on the first run. The settings
# are in worker/wrangler.jsonc, so every command runs in worker/.
# WRANGLER_SEND_METRICS stops wrangler from sending usage data to Cloudflare,
# and from asking about it.
WRANGLER_VERSION := 4.171.0
WRANGLER := cd worker && WRANGLER_SEND_METRICS=false npx --yes wrangler@$(WRANGLER_VERSION)

# `make dev` starts two programs, and Ctrl+C stops both:
# - The dev server, at http://127.0.0.1:3000. It rebuilds the site when a file
#   changes.
# - The Ask AI Worker, at http://127.0.0.1:8787. The dev server passes each
#   question of the chat on to it (site/src/server/ask.rs). Its lines in the
#   terminal start with "[worker]".
# worker/dev.sh starts the Worker next to the dev server and stops it after.
# The Worker needs Node, the prompt, and its secrets in worker/.dev.vars (see
# worker/.dev.vars.example). Without Node, only the dev server starts: the
# chat answers that it is not connected, and the rest of the site works.
.PHONY: dev
dev: prompt ## Start the dev server and the Ask AI Worker, and rebuild when files change
	WRANGLER_VERSION=$(WRANGLER_VERSION) worker/dev.sh cargo leptos watch $(SPLIT)

# Only the Worker of `make dev`, for the case that the dev server runs in
# another way, such as `make serve`.
.PHONY: worker-dev
worker-dev: prompt ## Start only the Ask AI Worker (needs Node)
	$(WRANGLER) dev --port 8787

# The rules and the knowledge of the Ask AI model, as one text file. The site
# binary writes it: lib/ask/ holds the rules and reads the PDFs, and the site
# adds its own text (site/src/server/prompt.rs). The build of the Worker copies
# the file (worker/build.rs).
.PHONY: prompt
prompt: ## Write the Ask AI prompt to target/ask/prompt.txt
	cargo run --quiet $(SITE) --no-default-features --features ssr -- prompt

.PHONY: serve
serve: ## Build once in debug mode and start the dev server
	cargo leptos serve $(SPLIT)

# The site as Cloudflare serves it. cargo-leptos writes the WebAssembly, the
# JS, the CSS, and the files of site/public/ to target/site. The export adds
# the pages as HTML files (site/src/server/export.rs), and writes the Ask AI
# prompt.
# The pages hold the date of the build, and GA_MEASUREMENT_ID when it is set.
.PHONY: build
build: ## Build the release site into target/site
	$(RELEASE_ENV) cargo leptos build $(RELEASE_FLAGS)
	$(RELEASE_ENV) $(SITE_ENV) target/release/portfolio-v4 export

# The same for a debug build, which compiles faster. The browser tests of
# `make e2e` use it.
.PHONY: build-debug
build-debug:
	cargo leptos build $(SPLIT)
	$(SITE_ENV) target/debug/portfolio-v4 export

# wrangler builds the Worker itself before it starts (`build` in
# worker/wrangler.jsonc).
.PHONY: preview
preview: build ## Build the release site and run it as Cloudflare would, at http://127.0.0.1:3000 (needs Node)
	$(WRANGLER) dev --port 3000

# What a deploy uploads, in target/deploy. Terraform uploads every file of a
# folder, so each folder holds only what Cloudflare must get.
# - worker/: the code of the Worker, as wrangler would upload it. --dry-run
#   builds and bundles the Worker and sends nothing. The name of the
#   WebAssembly file starts with a hash of its content, so the folder is
#   removed first: an old file must not stay next to the new one.
# - assets/: the files of target/site, without the files that .assetsignore
#   names (the .br and .gz copies), and without the two files that only
#   configure Cloudflare.
.PHONY: bundle
bundle: ## Write the files that a deploy uploads to target/deploy (needs Node, after `make build`)
	rm -rf target/deploy
	$(WRANGLER) deploy --dry-run --outdir ../target/deploy/worker
	rsync --archive \
		--exclude-from=target/site/.assetsignore --exclude=/.assetsignore --exclude=/_headers \
		target/site/ target/deploy/assets/

# Terraform publishes the site: infra/site holds the Worker, its code, its
# files, and its secrets (see "Hosting" in the README). infra/tf.sh runs
# Terraform with the credentials of infra/.env, or with the ones that CI sets.
# Terraform shows what it would change and asks before it does it. CI sets
# TF_APPLY_FLAGS=-auto-approve, because nobody can answer there
# (.github/workflows/ci.yml).
#
# The build puts GA_MEASUREMENT_ID into the pages. CI sets it. On a developer
# machine this target reads it from infra/.env, so both publish the same pages.
TF_APPLY_FLAGS ?=
.PHONY: deploy
deploy: export GA_MEASUREMENT_ID ?= $(shell sed -n 's/^GA_MEASUREMENT_ID=//p' infra/.env 2>/dev/null)
deploy: build bundle ## Build the release site and publish it to Cloudflare (needs Node and Terraform)
	infra/tf.sh site apply $(TF_APPLY_FLAGS)

# The files a browser downloads before the page is interactive, with their size
# on disk and their size after brotli compression. Run it after `make build`
# or `make e2e-release`: only a release build writes the .br files.
.PHONY: size
size: ## Print the sizes of the built WebAssembly, JS, and CSS files
	@ls target/site/pkg/*.br >/dev/null 2>&1 || { echo "error: no release build in target/site/pkg. Run 'make build' first." >&2; exit 1; }
	@printf '%-76s %10s %10s\n' 'file' 'bytes' 'brotli'
	@for file in target/site/pkg/*.wasm target/site/pkg/*.js target/site/pkg/*.css; do \
		printf '%-76s %10s %10s\n' "$${file#target/site/pkg/}" "$$(wc -c < "$$file")" "$$(wc -c < "$$file.br")"; \
	done

# ---------------------------------------------------------------------------
# Infrastructure

# infra/account is the setup that a deploy needs: the token of CI, the GitHub
# secrets and variables, and one secret of the Worker. Run these two by hand,
# after a change in that folder. They need infra/.env (see infra/.env.example)
# and a login of the GitHub CLI (`gh auth login`).
.PHONY: infra-plan
infra-plan: ## Show what `make infra-apply` would change (needs Terraform)
	infra/tf.sh account plan

.PHONY: infra-apply
infra-apply: ## Apply the account setup in infra/account (needs Terraform)
	infra/tf.sh account apply

# Needs no credentials: -backend=false keeps Terraform away from the state.
.PHONY: infra-check
infra-check: ## Check the format and the validity of the Terraform files (needs Terraform)
	terraform fmt -check -recursive infra
	@for root in account site; do \
		terraform -chdir=infra/$$root init -backend=false -input=false >/dev/null || exit 1; \
		terraform -chdir=infra/$$root validate || exit 1; \
	done

# ---------------------------------------------------------------------------
# Quality checks

# `cargo leptos test` runs the tests of the site crate, once for each of its
# two builds. The Ask AI rules are a crate of their own (lib/ask/). Its test
# of the real model (`make ask-eval`) is marked as ignored, so it does not run.
# Every feature of the ask crate: the rules that the Worker runs ("server"),
# and the builder of the prompt ("prompt").
ASK_FEATURES := server,prompt

.PHONY: test
test: ## Run the tests of the site (both builds) and of the Ask AI rules
	cargo leptos test
	cargo test --package ask --features $(ASK_FEATURES)

.PHONY: fmt
fmt: ## Format the Rust code
	cargo fmt --all

.PHONY: fmt-check
fmt-check: ## Fail if the Rust code is not formatted
	cargo fmt --all --check

# The two builds of the site compile different code (the "ssr" and "hydrate"
# features), so clippy must check each one. The Ask AI rules, the Worker, and
# the browser tests are crates of their own, so clippy checks them too. The
# Worker only compiles to WebAssembly. Its build prints a warning that it uses
# a placeholder prompt when `make prompt` did not run, which is fine here.
.PHONY: lint
lint: ## Run clippy on every crate and build, and treat warnings as errors
	cargo clippy $(SITE) --all-targets --features ssr -- -D warnings
	cargo clippy $(SITE) --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings
	cargo clippy --package ask --all-targets --features $(ASK_FEATURES) -- -D warnings
	cargo clippy --package site-worker --target wasm32-unknown-unknown -- -D warnings
	cargo clippy --package e2e --all-targets -- -D warnings

.PHONY: check
check: fmt-check lint test ## Run every check: formatting, clippy, and tests

# Minimum line coverage in percent. `make coverage` fails below it.
COVERAGE_MIN ?= 80

# Coverage counts only the code that unit tests can run. This pattern names the
# files it leaves out:
# - main.rs, lib.rs, app.rs, and pages.rs of the site: the start of the binary
#   and the pages. (It also leaves out lib/ask/src/lib.rs, which only holds
#   types.)
# - Everything in site/src/sections/, site/src/overlays/, and
#   site/src/components/: Leptos view code. The browser tests in e2e/ check it.
# - lib/ask/tests/: test code. Only `make ask-eval` runs its main test.
# Coverage counts all other code: site/src/logic/, site/src/server/, and
# lib/ask/src/. Logic that belongs to a view goes in site/src/logic/<view>/,
# with its tests, for example site/src/logic/terminal/commands.rs. The Worker in
# worker/ is not counted: it is the thin layer that talks to Cloudflare, and the
# browser tests check it.
COVERAGE_IGNORE := /src/(main|lib|app|pages)\.rs$$|/src/(sections|overlays|components)/|/lib/ask/tests/

# Builds a report from the data of the last `make coverage` run. It names both
# packages: without them the report shows only the site crate.
COVERAGE_REPORT := cargo llvm-cov report --package portfolio-v4 --package ask --ignore-filename-regex '$(COVERAGE_IGNORE)'

# Test coverage: how much of the code the tests run. This target runs the same
# three test runs as `make test` (the "ssr" and the "hydrate" builds of the
# site, and the Ask AI rules) with cargo-llvm-cov, and merges them into one
# report. A line counts as covered when a test of any run runs it.
# - It calls cargo, not `cargo leptos test`: cargo-llvm-cov must start the
#   tests itself to collect the data.
# - --no-report keeps the data of each run, so `report` can merge them.
# - The HTML report (target/llvm-cov/html/index.html) comes before the check
#   of the minimum, so it exists when the check fails.
# `make check` does not run this target: it would run every test twice.
.PHONY: coverage
coverage: ## Run the tests and report the line coverage (fails below COVERAGE_MIN)
	cargo llvm-cov clean --workspace
	cargo llvm-cov --no-report --package portfolio-v4 --no-default-features --features ssr
	cargo llvm-cov --no-report --package portfolio-v4 --lib --no-default-features --features hydrate
	cargo llvm-cov --no-report --package ask --features $(ASK_FEATURES)
	$(COVERAGE_REPORT) --html
	$(COVERAGE_REPORT) --fail-under-lines $(COVERAGE_MIN)

# CI puts this table into the summary of the run.
.PHONY: coverage-table
coverage-table: ## Print the coverage table of the last `make coverage` run
	@$(COVERAGE_REPORT)

# Browser tests with Playwright, in the e2e/ crate. playwright-rs brings its own
# Playwright driver, with Node inside, so the project needs no Node. Run
# `make e2e-setup` once, then `make e2e`.
.PHONY: e2e-setup
e2e-setup: ## Install the Chromium for the browser tests
	cargo run -p e2e --bin install-browsers

# Chromium needs system libraries that a fresh Linux machine may lack. This
# target also installs them with the system package manager, so it uses sudo.
# CI runs it (.github/workflows/ci.yml); a new Linux machine may need it once.
.PHONY: e2e-setup-deps
e2e-setup-deps: ## Install the Chromium and its system libraries (uses sudo)
	cargo run -p e2e --bin install-browsers -- --with-deps

# The browser tests run against the exported site on `wrangler dev`: the same
# files, the same Worker, and the same runtime as on Cloudflare. e2e/run.sh
# starts it, runs `cargo test` in e2e/, and stops it. The script points the Ask
# AI chat at a stand-in for OpenAI that the tests start (e2e/src/openai.rs), so
# a test run spends no money.
.PHONY: e2e
e2e: build-debug ## Run the browser tests against a fresh debug build (needs Node)
	WRANGLER_VERSION=$(WRANGLER_VERSION) e2e/run.sh

# The same tests against the release build: the size-optimized WebAssembly of
# the `wasm-release` profile, after wasm-opt, with the hashed file names of
# `make build`. This is the build that Cloudflare serves, and CI tests it. The
# build takes several minutes longer than `make e2e`.
.PHONY: e2e-release
e2e-release: build ## Run the browser tests against a release build (CI runs this, needs Node)
	WRANGLER_VERSION=$(WRANGLER_VERSION) e2e/run.sh

# Asks the real model about 30 test questions and checks each answer: it must
# answer from the sources, and block what is not about Daniel
# (lib/ask/tests/eval.rs). It writes the prompt first, so the model gets the
# text that the next build of the Worker holds. It needs OPENAI_API_KEY in
# worker/.dev.vars, and one run costs less than one US cent with gpt-6-luna.
# Run it after a change to the rules, the sources, or the model.
.PHONY: ask-eval
ask-eval: prompt ## Check the answers of the real Ask AI model (needs OPENAI_API_KEY, costs money)
	cargo test --package ask --features $(ASK_FEATURES) --test eval -- --ignored --nocapture the_model_follows_the_rules

# ---------------------------------------------------------------------------
# Rust/UI components

# Usage: make add NAME=card, or several at once: make add NAME="card dialog".
# `ui` reads ui_config.toml and Cargo.toml from the folder where it runs, so it
# runs in site/. It copies the files without a final newline, so cargo fmt runs
# after it.
.PHONY: add
add: ## Add Rust/UI components (make add NAME="card dialog")
	@if [ -z "$(NAME)" ]; then echo 'usage: make add NAME="card dialog"' >&2; exit 1; fi
	cd site && ui add $(NAME)
	cargo fmt --all

# The Rust/UI theme imports tw-animate-css. We keep a copy of its one CSS file in
# site/style/, so the build needs no Node. This target replaces that copy with the file
# from the npm registry, after it checks the package's sha512 checksum.
# Needs curl, jq, openssl, and tar.
.PHONY: update-tw-animate
update-tw-animate: ## Update site/style/tw-animate.css (pin with TW_ANIMATE_VERSION=1.4.0)
	@set -eu; \
	tmp=$$(mktemp -d); \
	trap 'rm -rf "$$tmp"' EXIT; \
	meta=$$(curl -fsSL "https://registry.npmjs.org/tw-animate-css/$(TW_ANIMATE_VERSION)"); \
	version=$$(printf '%s' "$$meta" | jq -r '.version'); \
	tarball=$$(printf '%s' "$$meta" | jq -r '.dist.tarball'); \
	integrity=$$(printf '%s' "$$meta" | jq -r '.dist.integrity'); \
	curl -fsSL "$$tarball" -o "$$tmp/package.tgz"; \
	actual="sha512-$$(openssl dgst -sha512 -binary "$$tmp/package.tgz" | openssl base64 -A)"; \
	if [ "$$actual" != "$$integrity" ]; then \
		echo "error: checksum mismatch for tw-animate-css $$version" >&2; \
		exit 1; \
	fi; \
	tar -xzf "$$tmp/package.tgz" -C "$$tmp" package/dist/tw-animate.css; \
	old=$$(sed -n '1s/^\/\* tw-animate-css \([^ ]*\) .*/\1/p' "$(TW_ANIMATE_FILE)" 2>/dev/null || true); \
	{ \
		printf '/* tw-animate-css %s from npm. Do not edit: run `make update-tw-animate`. */\n' "$$version"; \
		cat "$$tmp/package/dist/tw-animate.css"; \
	} > "$$tmp/tw-animate.css"; \
	mv "$$tmp/tw-animate.css" "$(TW_ANIMATE_FILE)"; \
	echo "tw-animate-css: $${old:-none} -> $$version ($(TW_ANIMATE_FILE))"

# The site serves its own font files, so a visit sends no request to a font
# service. This target downloads the latin subset (English, Portuguese, and
# Spanish) of each font from Fontsource into site/public/fonts/.
# Pin a release with FONTSOURCE_VERSION, for example FONTSOURCE_VERSION=5.2.5.
FONTSOURCE_VERSION ?= latest
FONT_FILES := \
	barlow-condensed:latin-700-normal \
	barlow:latin-400-normal \
	barlow:latin-500-normal \
	barlow:latin-600-normal \
	jetbrains-mono:latin-400-normal \
	jetbrains-mono:latin-500-normal

.PHONY: update-fonts
update-fonts: ## Download the font files into site/public/fonts/
	@set -eu; \
	mkdir -p site/public/fonts; \
	for entry in $(FONT_FILES); do \
		family=$${entry%%:*}; \
		style=$${entry#*:}; \
		out="site/public/fonts/$$family-$$style.woff2"; \
		curl -fsSL "https://cdn.jsdelivr.net/fontsource/fonts/$$family@$(FONTSOURCE_VERSION)/$$style.woff2" -o "$$out"; \
		echo "saved $$out"; \
	done

# ---------------------------------------------------------------------------
# Design (Penpot)

# Penpot is the design tool. Its setup, its commands, and the backups of its data
# are in penpot/, which is a separate, private git repository. This repository
# ignores that folder. Each target below only calls the same target, without the
# "penpot-" prefix, in penpot/Makefile. See penpot/README.md.
#
# One clone serves the main checkout and every git worktree. `--git-common-dir`
# is the .git folder that all of them share, and the clone sits next to it. Set
# PENPOT_DIR to use another folder.
PENPOT_DIR ?= $(abspath $(shell git rev-parse --path-format=absolute --git-common-dir)/../penpot)

# The private repository has the name of this one plus "-penpot".
PENPOT_REPO ?= $(patsubst %.git,%,$(shell git remote get-url origin))-penpot.git

# Variables from the command line, such as BACKUP=<commit> or YES=1, reach the
# inner make without more work: make passes them on.
PENPOT_MAKE = $(MAKE) --no-print-directory -C "$(PENPOT_DIR)"

.PHONY: penpot-clone
penpot-clone: ## Clone the private Penpot repository into penpot/ (on a new machine)
	@if [ -e "$(PENPOT_DIR)/.git" ]; then \
		echo "already there: $(PENPOT_DIR)"; \
	else \
		git clone "$(PENPOT_REPO)" "$(PENPOT_DIR)"; \
	fi

.PHONY: penpot-check
penpot-check:
	@if [ ! -f "$(PENPOT_DIR)/Makefile" ]; then \
		echo "error: no Penpot repository in $(PENPOT_DIR). Run 'make penpot-clone'." >&2; \
		exit 1; \
	fi

.PHONY: penpot-up
penpot-up: penpot-check ## Start Penpot at http://localhost:9001
	@$(PENPOT_MAKE) up

.PHONY: penpot-down
penpot-down: penpot-check ## Stop Penpot (the designs stay in Docker volumes)
	@$(PENPOT_MAKE) down

.PHONY: penpot-logs
penpot-logs: penpot-check ## Follow the Penpot logs
	@$(PENPOT_MAKE) logs

# Claude Code saves an MCP server for one project folder. PROJECT_DIR tells the
# inner make to register this folder, not penpot/.
.PHONY: penpot-mcp
penpot-mcp: penpot-check ## Register Penpot's MCP server in Claude Code and Codex
	@$(PENPOT_MAKE) mcp PROJECT_DIR="$(CURDIR)"

.PHONY: penpot-backup
penpot-backup: penpot-check ## Save the Penpot data and commit it in penpot/ (one commit is one backup)
	@$(PENPOT_MAKE) backup

.PHONY: penpot-history
penpot-history: penpot-check ## List the Penpot backup versions
	@$(PENPOT_MAKE) history

.PHONY: penpot-restore
penpot-restore: penpot-check ## Replace all Penpot data with a backup (the newest, or BACKUP=<commit>)
	@$(PENPOT_MAKE) restore

.PHONY: penpot-push
penpot-push: penpot-check ## Send the Penpot backup commits to GitHub
	@$(PENPOT_MAKE) push

.PHONY: penpot-pull
penpot-pull: penpot-check ## Get the newest Penpot backups from GitHub
	@$(PENPOT_MAKE) pull

# ---------------------------------------------------------------------------
# Cleanup

.PHONY: clean
clean: ## Delete build output (target/)
	cargo clean
