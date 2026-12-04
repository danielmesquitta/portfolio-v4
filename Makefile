# Developer tasks. Run `make` or `make help` to list them.

.DEFAULT_GOAL := help

# npm version of tw-animate-css to download: "latest" or an exact version, such as 1.4.0.
TW_ANIMATE_VERSION ?= latest
TW_ANIMATE_FILE := style/tw-animate.css

.PHONY: help
help: ## List the available targets
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "}; {printf "  %-20s %s\n", $$1, $$2}'

# ---------------------------------------------------------------------------
# Setup

.PHONY: setup
setup: ## Install the tools this project needs (WASM target, cargo-leptos, ui, cargo-llvm-cov)
	rustup target add wasm32-unknown-unknown
	cargo install --locked cargo-leptos
	cargo install --locked ui-cli
	cargo install --locked cargo-llvm-cov

# ---------------------------------------------------------------------------
# Run and build

# Every cargo-leptos command passes --split. The overlays are a lazy function
# (`overlay_views` in src/overlays/mod.rs), and --split moves their code out of
# the main WebAssembly file into a file of its own. A build without the flag
# gives a page that never becomes interactive: its JS asks for a module that
# only --split creates. cargo-leptos reads this setting from the command line
# only, so it cannot live in Cargo.toml.
SPLIT := --split

# A release build is what a host runs. On top of --split:
# - --precompress writes a .br and a .gz file next to each site file. The
#   server sends those to a browser that accepts them, which makes the
#   WebAssembly file about 3.5 times smaller on the wire.
# - LEPTOS_HASH_FILES=true puts a hash of the content into each file name in
#   target/site/pkg, such as portfolio-v4.<hash>.wasm, and writes the hashes to
#   target/release/hash.txt. A new build has new names, so a browser may keep
#   these files for a year (src/server/http.rs). The server needs the same
#   variable when it runs, and hash.txt next to its binary.
# Debug builds keep the plain names, so `make dev` reloads as usual.
RELEASE_ENV := LEPTOS_HASH_FILES=true
RELEASE_FLAGS := --release --precompress $(SPLIT)

.PHONY: dev
dev: ## Start the dev server and rebuild when files change
	cargo leptos watch $(SPLIT)

.PHONY: serve
serve: ## Build once in debug mode and start the server
	cargo leptos serve $(SPLIT)

.PHONY: build
build: ## Build the release site into target/site and target/release
	$(RELEASE_ENV) cargo leptos build $(RELEASE_FLAGS)

.PHONY: start
start: ## Build in release mode and start the server
	$(RELEASE_ENV) cargo leptos serve $(RELEASE_FLAGS)

# The files a browser downloads before the page is interactive, with their size
# on disk and their size on the wire (brotli). Run it after `make build` or
# `make e2e-release`: only a release build writes the .br files.
.PHONY: size
size: ## Print the sizes of the built WebAssembly, JS, and CSS files
	@ls target/site/pkg/*.br >/dev/null 2>&1 || { echo "error: no release build in target/site/pkg. Run 'make build' first." >&2; exit 1; }
	@printf '%-76s %10s %10s\n' 'file' 'bytes' 'brotli'
	@for file in target/site/pkg/*.wasm target/site/pkg/*.js target/site/pkg/*.css; do \
		printf '%-76s %10s %10s\n' "$${file#target/site/pkg/}" "$$(wc -c < "$$file")" "$$(wc -c < "$$file.br")"; \
	done

# ---------------------------------------------------------------------------
# Quality checks

.PHONY: test
test: ## Run the tests for the server and the browser builds
	cargo leptos test

.PHONY: fmt
fmt: ## Format the Rust code
	cargo fmt --all

.PHONY: fmt-check
fmt-check: ## Fail if the Rust code is not formatted
	cargo fmt --all --check

# The server and the browser builds compile different code (the "ssr" and
# "hydrate" features), so clippy must check each one. The browser tests in e2e/
# are a crate of their own, so clippy checks them too.
.PHONY: lint
lint: ## Run clippy on both builds and the browser tests, and treat warnings as errors
	cargo clippy --all-targets --features ssr -- -D warnings
	cargo clippy --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings
	cargo clippy -p e2e --all-targets -- -D warnings

.PHONY: check
check: fmt-check lint test ## Run every check: formatting, clippy, and tests

# Minimum line coverage in percent. `make coverage` fails below it.
COVERAGE_MIN ?= 80

# Coverage counts only the code that unit tests can run. This pattern names the
# files it leaves out:
# - src/main.rs, lib.rs, app.rs, and pages.rs: the server start and the pages.
# - Everything in src/sections/, src/overlays/, and src/components/: Leptos view
#   code. The browser tests in e2e/ check it.
# - src/server/ask/eval.rs: test code that only `make ask-eval` runs.
# Coverage counts all other code: src/logic/ and src/server/. Logic that
# belongs to a view goes in src/logic/<view>/, with its tests, for example
# src/logic/terminal/commands.rs.
COVERAGE_IGNORE := /src/(main|lib|app|pages)\.rs$$|/src/(sections|overlays|components)/|/src/server/ask/eval\.rs$$

# Builds a report from the data of the last `make coverage` run.
COVERAGE_REPORT := cargo llvm-cov report --ignore-filename-regex '$(COVERAGE_IGNORE)'

# Test coverage: how much of the code the tests run. This target runs the same
# two test runs as `make test` (the "ssr" and the "hydrate" builds) with
# cargo-llvm-cov, and merges them into one report. A line counts as covered
# when a test of either build runs it.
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

# The two variables point the Ask AI chat at a stand-in for OpenAI that the
# tests start (e2e/src/openai.rs), so a test run spends no money. They win over
# the values in .env. The site server and the tests both read OPENAI_BASE_URL.
E2E_ENV := OPENAI_API_KEY=e2e-test-key OPENAI_BASE_URL=http://127.0.0.1:4010/v1

# cargo-leptos builds the site, starts the server, runs `end2end-cmd` from
# Cargo.toml (`cargo test`) in e2e/, and stops the server.
.PHONY: e2e
e2e: ## Run the browser tests against a fresh build
	$(E2E_ENV) cargo leptos end-to-end $(SPLIT)

# The same tests against the release build: the size-optimized WebAssembly of
# the `wasm-release` profile, after wasm-opt, with the compressed files and the
# hashed file names of `make build`. This is the build a host runs, and CI
# tests it. The build takes several minutes longer than `make e2e`.
.PHONY: e2e-release
e2e-release: ## Run the browser tests against a release build (CI runs this)
	$(E2E_ENV) $(RELEASE_ENV) cargo leptos end-to-end $(RELEASE_FLAGS)

# Asks the real model about 30 test questions and checks each answer: it must
# answer from the sources, and block what is not about Daniel. It needs
# OPENAI_API_KEY in .env, and one run costs less than one US cent with
# gpt-6-luna. Run it after a change to the rules, the sources, or the model.
.PHONY: ask-eval
ask-eval: ## Check the answers of the real Ask AI model (needs OPENAI_API_KEY, costs money)
	cargo test --features ssr --lib -- --ignored --nocapture ask::

# ---------------------------------------------------------------------------
# Redis (the shared store of the Ask AI limits)

# compose.yaml describes a Redis for this machine. The server uses it when .env
# has REDIS_URL=redis://127.0.0.1:6379 and an ASK_LIMIT_SECRET. Without
# REDIS_URL the server counts in memory and needs no Redis.
# The tests do not use it: each test of the Redis limiter starts a Redis
# container of its own (src/server/ask/limit/redis.rs).
# Set REDIS_PORT when port 6379 is taken.
REDIS_PORT ?= 6379
export REDIS_PORT

.PHONY: redis-up
redis-up: ## Start a local Redis at 127.0.0.1:6379 (needs Docker)
	docker compose up --detach --wait redis

.PHONY: redis-down
redis-down: ## Stop the local Redis (its counts are gone)
	docker compose down

# ---------------------------------------------------------------------------
# Rust/UI components

# Usage: make add NAME=card, or several at once: make add NAME="card dialog".
# `ui add` copies the files without a final newline, so cargo fmt runs after it.
.PHONY: add
add: ## Add Rust/UI components (make add NAME="card dialog")
	@if [ -z "$(NAME)" ]; then echo 'usage: make add NAME="card dialog"' >&2; exit 1; fi
	ui add $(NAME)
	cargo fmt

# The Rust/UI theme imports tw-animate-css. We keep a copy of its one CSS file in
# style/, so the build needs no Node. This target replaces that copy with the file
# from the npm registry, after it checks the package's sha512 checksum.
# Needs curl, jq, openssl, and tar.
.PHONY: update-tw-animate
update-tw-animate: ## Update style/tw-animate.css (pin with TW_ANIMATE_VERSION=1.4.0)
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
# Spanish) of each font from Fontsource into public/fonts/.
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
update-fonts: ## Download the font files into public/fonts/
	@set -eu; \
	mkdir -p public/fonts; \
	for entry in $(FONT_FILES); do \
		family=$${entry%%:*}; \
		style=$${entry#*:}; \
		out="public/fonts/$$family-$$style.woff2"; \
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
