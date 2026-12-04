#!/usr/bin/env bash
# Runs the browser tests against the site in target/site, served by
# `wrangler dev`: the same files, the same Worker, and the same runtime as on
# Cloudflare. `make e2e` and `make e2e-release` build the site first and then
# call this script.
#
# It starts wrangler, waits until the site answers, runs `cargo test` in this
# folder, and stops wrangler.
set -euo pipefail

: "${WRANGLER_VERSION:?set WRANGLER_VERSION (the Makefile does)}"

# The port of the site. It matches DEFAULT_BASE_URL in e2e/src/lib.rs.
SITE_PORT=3000
# The stand-in for OpenAI that the tests start (e2e/src/openai.rs). The Worker
# sends its Ask AI requests there, and the tests read the same variable to
# know where to listen.
export OPENAI_BASE_URL="http://127.0.0.1:4010/v1"
# wrangler sends usage data to Cloudflare unless this says no.
export WRANGLER_SEND_METRICS=false
# How long wrangler may take to start. It compiles the Worker first.
START_SECONDS=600

repo=$(cd "$(dirname "$0")/.." && pwd)
# A new folder for the storage of the Worker. The Ask AI limits count there,
# so every run starts with full budgets.
state=$(mktemp -d)
log="$state/wrangler.log"

# Job control gives wrangler a process group of its own, so the trap can stop
# it together with the processes that it starts.
set -m
(
  cd "$repo/worker"
  exec npx --yes "wrangler@$WRANGLER_VERSION" dev \
    --port "$SITE_PORT" \
    --persist-to "$state" \
    --var OPENAI_API_KEY:e2e-test-key \
    --var ASK_LIMIT_SECRET:e2e-test-secret \
    --var "OPENAI_BASE_URL:$OPENAI_BASE_URL"
) >"$log" 2>&1 &
wrangler=$!
set +m

stop() {
  kill -TERM -- "-$wrangler" 2>/dev/null || true
  wait "$wrangler" 2>/dev/null || true
  rm -rf "$state"
}
trap stop EXIT

echo "starting wrangler dev on port $SITE_PORT..."
for ((second = 0; ; second++)); do
  if curl --silent --fail --output /dev/null "http://127.0.0.1:$SITE_PORT/"; then
    break
  fi
  if ! kill -0 "$wrangler" 2>/dev/null || ((second >= START_SECONDS)); then
    echo "error: wrangler dev did not start. Its output:" >&2
    cat "$log" >&2
    exit 1
  fi
  sleep 1
done

cd "$repo/e2e"
if ! cargo test; then
  echo "The output of wrangler dev:" >&2
  cat "$log" >&2
  exit 1
fi
