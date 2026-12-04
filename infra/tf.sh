#!/usr/bin/env bash
# Runs Terraform in one of the two folders next to this script:
#
#   infra/tf.sh account plan      # the account setup, by hand
#   infra/tf.sh site apply        # one deploy, as `make deploy` does
#
# It gives Terraform what it needs to sign in, so no secret is in a Terraform
# file or on the command line. On a developer machine the values come from
# infra/.env (see infra/.env.example). CI sets the same names itself.
set -euo pipefail

if (($# < 2)); then
  echo "usage: infra/tf.sh <account|site> <terraform arguments>" >&2
  exit 2
fi
root=$1
shift

here=$(cd "$(dirname "$0")" && pwd)
if [[ ! -d "$here/$root" ]]; then
  echo "error: no folder infra/$root" >&2
  exit 2
fi

if [[ -f "$here/.env" ]]; then
  set -a
  # shellcheck source=/dev/null
  . "$here/.env"
  set +a
fi

: "${CLOUDFLARE_API_TOKEN:?set CLOUDFLARE_API_TOKEN (see infra/.env.example)}"
: "${CLOUDFLARE_ACCOUNT_ID:?set CLOUDFLARE_ACCOUNT_ID (see infra/.env.example)}"

# The account id is not in the repository, so Terraform gets it from here.
export TF_VAR_account_id=$CLOUDFLARE_ACCOUNT_ID

# The state is in an R2 bucket, which speaks the S3 API at this address.
export AWS_ENDPOINT_URL_S3="https://$CLOUDFLARE_ACCOUNT_ID.r2.cloudflarestorage.com"

# R2 takes a Cloudflare API token as S3 credentials: the key id is the id of
# the token, and the secret key is the SHA-256 hash of its value. CI gets both
# as secrets. A developer machine works them out from the token.
# https://developers.cloudflare.com/r2/api/tokens/
if [[ -z "${AWS_ACCESS_KEY_ID:-}" ]]; then
  AWS_ACCESS_KEY_ID=$(
    curl --fail --silent --show-error \
      --header "Authorization: Bearer $CLOUDFLARE_API_TOKEN" \
      https://api.cloudflare.com/client/v4/user/tokens/verify | jq --raw-output .result.id
  )
  AWS_SECRET_ACCESS_KEY=$(printf '%s' "$CLOUDFLARE_API_TOKEN" | sha256sum | cut -d' ' -f1)
  export AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY
fi

# Only the account setup writes to GitHub and needs these values.
if [[ $root == account ]]; then
  export TF_VAR_openai_api_key=${OPENAI_API_KEY:?set OPENAI_API_KEY (see infra/.env.example)}
  export TF_VAR_ga_measurement_id=${GA_MEASUREMENT_ID:-}
  if [[ -z "${GITHUB_TOKEN:-}" ]]; then
    GITHUB_TOKEN=$(gh auth token)
    export GITHUB_TOKEN
  fi
fi

# `init` downloads the providers and connects to the state. It prints a lot,
# so its output shows only when it fails.
if ! output=$(terraform -chdir="$here/$root" init -input=false -reconfigure 2>&1); then
  echo "$output" >&2
  exit 1
fi

exec terraform -chdir="$here/$root" "$@"
