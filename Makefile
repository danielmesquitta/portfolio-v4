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
	cargo fmt

.PHONY: fmt-check
fmt-check: ## Fail if the Rust code is not formatted
	cargo fmt --check

# The server and the browser builds compile different code (the "ssr" and
# "hydrate" features), so clippy must check each one.
.PHONY: lint
lint: ## Run clippy on both builds and treat warnings as errors
	cargo clippy --all-targets --features ssr -- -D warnings
	cargo clippy --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings

.PHONY: check
check: fmt-check lint test ## Run every check: formatting, clippy, and tests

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

# ---------------------------------------------------------------------------
# Cleanup

.PHONY: clean
clean: ## Delete build output (target/)
	cargo clean
