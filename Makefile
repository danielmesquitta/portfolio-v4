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
setup: ## Install the tools this project needs (WASM target, cargo-leptos, ui)
	rustup target add wasm32-unknown-unknown
	cargo install --locked cargo-leptos
	cargo install --locked ui-cli

# ---------------------------------------------------------------------------
# Run and build

.PHONY: dev
dev: ## Start the dev server and rebuild when files change
	cargo leptos watch

.PHONY: serve
serve: ## Build once in debug mode and start the server
	cargo leptos serve

.PHONY: build
build: ## Build the release site into target/site and target/release
	cargo leptos build --release

.PHONY: start
start: ## Build in release mode and start the server
	cargo leptos serve --release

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

# Browser tests with Playwright, in the e2e/ crate. playwright-rs brings its own
# Playwright driver, with Node inside, so the project needs no Node. Run
# `make e2e-setup` once, then `make e2e`.
.PHONY: e2e-setup
e2e-setup: ## Install the Chromium for the browser tests
	cargo run -p e2e --bin install-browsers

# Chromium needs system libraries that a fresh Linux machine may lack. This
# target installs them with the system package manager, so it uses sudo. CI
# runs it (.github/workflows/ci.yml); a new Linux machine may need it once.
.PHONY: e2e-setup-deps
e2e-setup-deps: ## Install the Chromium and its system libraries (uses sudo)
	cargo run -p e2e --bin install-browsers -- --with-deps

# cargo-leptos builds the site, starts the server, runs `end2end-cmd` from
# Cargo.toml (`cargo test`) in e2e/, and stops the server.
#
# The two variables point the Ask AI chat at a stand-in for OpenAI that the
# tests start (e2e/src/openai.rs), so a test run spends no money. They win over
# the values in .env. The site server and the tests both read OPENAI_BASE_URL.
.PHONY: e2e
e2e: ## Run the browser tests against a fresh build
	OPENAI_API_KEY=e2e-test-key OPENAI_BASE_URL=http://127.0.0.1:4010/v1 cargo leptos end-to-end

# Asks the real model about 30 test questions and checks each answer: it must
# answer from the sources, and block what is not about Daniel. It also downloads
# the real resume. It needs OPENAI_API_KEY in .env, and one run costs less than
# one US cent with gpt-6-luna. Run it after a change to the rules or the model.
.PHONY: ask-eval
ask-eval: ## Check the answers of the real Ask AI model (needs OPENAI_API_KEY, costs money)
	cargo test --features ssr --lib -- --ignored --nocapture ask::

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

# Penpot is the design tool. It runs in Docker and keeps its data in Docker
# volumes, so `penpot-down` does not delete any design. See penpot/README.md.
PENPOT_ENV := penpot/.env
PENPOT_URL := http://localhost:9001
PENPOT_COMPOSE := docker compose --env-file $(PENPOT_ENV) -p penpot -f penpot/docker-compose.yaml

# First run: create penpot/.env from the example, with a random secret key.
$(PENPOT_ENV):
	@cp penpot/.env.example $@
	@chmod 600 $@
	@sed -i "s/^PENPOT_SECRET_KEY=$$/PENPOT_SECRET_KEY=$$(openssl rand -hex 32)/" $@
	@echo "created $@"

.PHONY: penpot-up
penpot-up: $(PENPOT_ENV) ## Start Penpot at http://localhost:9001
	$(PENPOT_COMPOSE) up -d
	@echo "Penpot: $(PENPOT_URL) (the first start takes about a minute)"

.PHONY: penpot-down
penpot-down: $(PENPOT_ENV) ## Stop Penpot (the designs stay in Docker volumes)
	$(PENPOT_COMPOSE) down

.PHONY: penpot-logs
penpot-logs: $(PENPOT_ENV) ## Follow the Penpot logs
	$(PENPOT_COMPOSE) logs -f --tail 100

# MCP (Model Context Protocol) lets an agent call tools on another program. This
# target adds Penpot's MCP server to Claude Code (for this project only) and to
# Codex (for all projects). The output is hidden because the URL contains the key.
# Run it again when the key changes.
.PHONY: penpot-mcp
penpot-mcp: $(PENPOT_ENV) ## Register Penpot's MCP server in Claude Code and Codex
	@set -eu; \
	key=$$(sed -n 's/^PENPOT_MCP_KEY=//p' $(PENPOT_ENV)); \
	if [ -z "$$key" ]; then \
		echo "error: PENPOT_MCP_KEY is empty in $(PENPOT_ENV). See penpot/README.md." >&2; \
		exit 1; \
	fi; \
	url="$(PENPOT_URL)/mcp/stream?userToken=$$key"; \
	claude mcp remove --scope local penpot >/dev/null 2>&1 || true; \
	claude mcp add --transport http --scope local penpot "$$url" >/dev/null; \
	codex mcp remove penpot >/dev/null 2>&1 || true; \
	codex mcp add penpot --url "$$url" >/dev/null; \
	echo "Registered 'penpot' in Claude Code (this project) and Codex."; \
	echo "Start a new agent session to load it."

# Penpot keeps its data in two Docker volumes: the database (files, pages, tokens,
# your account) and the assets folder (uploaded images and fonts). A backup needs
# both. Each backup is one folder in penpot/backups/, which git ignores because the
# database holds your account data.
PENPOT_BACKUPS := penpot/backups

# The files are written to a ".partial" folder first, so a failed run never looks
# like a complete backup.
.PHONY: penpot-backup
penpot-backup: $(PENPOT_ENV) ## Save all Penpot data to penpot/backups/
	@set -eu; \
	if ! $(PENPOT_COMPOSE) exec -T penpot-postgres pg_isready -U penpot >/dev/null 2>&1; then \
		echo "error: Penpot is not running. Run 'make penpot-up' first." >&2; \
		exit 1; \
	fi; \
	dir="$(PENPOT_BACKUPS)/$$(date +%Y-%m-%d_%H%M%S)"; \
	mkdir -p "$$dir.partial"; \
	chmod 700 "$(PENPOT_BACKUPS)"; \
	$(PENPOT_COMPOSE) exec -T penpot-postgres pg_dump -U penpot -Fc penpot > "$$dir.partial/db.dump"; \
	$(PENPOT_COMPOSE) --progress quiet run --rm --no-deps -T --entrypoint tar penpot-backend \
		-czf - -C /opt/data assets > "$$dir.partial/assets.tar.gz"; \
	sed -n 's/^PENPOT_VERSION=//p' $(PENPOT_ENV) > "$$dir.partial/penpot-version.txt"; \
	mv "$$dir.partial" "$$dir"; \
	echo "saved $$dir ($$(du -sh "$$dir" | cut -f1))"

# This deletes the current Penpot data first, so it asks before it starts. Pass
# YES=1 to skip the question. It also works on a machine with no Penpot data at
# all: it starts the database, loads the backup, then starts the other services.
.PHONY: penpot-restore
penpot-restore: $(PENPOT_ENV) ## Replace all Penpot data with a backup (make penpot-restore BACKUP=penpot/backups/<name>)
	@set -eu; \
	b="$(BACKUP)"; \
	if [ -z "$$b" ] || [ ! -f "$$b/db.dump" ] || [ ! -f "$$b/assets.tar.gz" ]; then \
		echo "usage: make penpot-restore BACKUP=$(PENPOT_BACKUPS)/<name>" >&2; \
		echo "backups in $(PENPOT_BACKUPS):" >&2; \
		ls -1 "$(PENPOT_BACKUPS)" 2>/dev/null >&2 || echo "  (none)" >&2; \
		exit 1; \
	fi; \
	saved=$$(cat "$$b/penpot-version.txt" 2>/dev/null || true); \
	now=$$(sed -n 's/^PENPOT_VERSION=//p' $(PENPOT_ENV)); \
	if [ -n "$$saved" ] && [ "$$saved" != "$$now" ]; then \
		echo "warning: the backup is from Penpot $$saved, and $(PENPOT_ENV) sets $$now." >&2; \
		echo "         A newer Penpot can load an older backup. An older Penpot cannot load a newer one." >&2; \
	fi; \
	if [ "$(YES)" != "1" ]; then \
		printf 'This deletes the current Penpot data and loads %s.\nType "yes" to continue: ' "$$b"; \
		read answer; \
		if [ "$$answer" != "yes" ]; then echo "stopped: nothing was changed"; exit 1; fi; \
	fi; \
	$(PENPOT_COMPOSE) up -d --wait penpot-postgres; \
	$(PENPOT_COMPOSE) stop penpot-frontend penpot-backend penpot-exporter penpot-mcp penpot-admin-console >/dev/null 2>&1 || true; \
	$(PENPOT_COMPOSE) exec -T penpot-postgres dropdb -U penpot --if-exists --force penpot; \
	$(PENPOT_COMPOSE) exec -T penpot-postgres createdb -U penpot penpot; \
	$(PENPOT_COMPOSE) exec -T penpot-postgres pg_restore -U penpot -d penpot --no-owner --exit-on-error < "$$b/db.dump"; \
	$(PENPOT_COMPOSE) --progress quiet run --rm --no-deps -T --user 0 --entrypoint sh penpot-backend \
		-c 'find /opt/data/assets -mindepth 1 -delete && tar -xzf - -C /opt/data' < "$$b/assets.tar.gz"; \
	$(PENPOT_COMPOSE) up -d; \
	echo "restored $$b"; \
	echo "Open $(PENPOT_URL) and log in again."

# ---------------------------------------------------------------------------
# Cleanup

.PHONY: clean
clean: ## Delete build output (target/)
	cargo clean
