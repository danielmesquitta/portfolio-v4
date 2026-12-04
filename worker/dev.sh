#!/usr/bin/env bash
# Runs a command with the Ask AI Worker next to it, and stops the Worker when
# the command ends. `make dev` uses it:
#
#   worker/dev.sh cargo leptos watch --split
#
# The Worker runs in `wrangler dev` on port 8787, where the dev server sends
# the Ask AI questions (site/src/server/ask.rs). Its output has "[worker]" at the
# start of each line. Ctrl+C stops the command, and then this script stops
# wrangler.
set -euo pipefail

: "${WRANGLER_VERSION:?set WRANGLER_VERSION (the Makefile does)}"
if (($# == 0)); then
  echo "usage: worker/dev.sh <command> [arguments]" >&2
  exit 2
fi

# The port of the Worker. It matches DEFAULT_WORKER_URL in site/src/server/ask.rs.
WORKER_PORT=8787

# wrangler is a Node program. Without Node the site still works, and the chat
# answers that it is not connected.
if ! command -v npx >/dev/null; then
  echo "note: no Node (npx) on this machine, so the Ask AI Worker does not start." >&2
  exec "$@"
fi

# wrangler sends usage data to Cloudflare unless this says no.
export WRANGLER_SEND_METRICS=false

worker_folder=$(cd "$(dirname "$0")" && pwd)

# Job control gives wrangler a process group of its own, so `stop` can end it
# together with the processes that it starts. It reads no keys: Ctrl+C belongs
# to the command.
set -m
{
  cd "$worker_folder"
  npx --yes "wrangler@$WRANGLER_VERSION" dev --port "$WORKER_PORT" </dev/null 2>&1 |
    awk '{ print "[worker] " $0; fflush() }'
} &
worker=$!
set +m

stop() {
  kill -TERM -- "-$worker" 2>/dev/null || true
  wait "$worker" 2>/dev/null || true
}
trap stop EXIT
# Ctrl+C reaches the command too. This empty trap keeps the shell alive until
# the command ends, so the script leaves through `stop`, with the status of
# the command.
trap : INT
trap 'exit 143' TERM HUP

"$@"
