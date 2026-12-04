# The account setup: what must exist before a deploy can run. Apply it by hand
# with `make infra-apply`, on a machine that has infra/.env. CI never runs it.
#
# It creates:
# - The token that CI deploys with, and the GitHub secrets and variables that
#   hold it (.github/workflows/ci.yml reads them).
# - The secret ASK_LIMIT_SECRET of the Worker.
# It also takes over the bucket that stores the Terraform state.
#
# The other folder, infra/site, publishes the Worker. It runs on every deploy
# and reads the two secrets of the Worker from the outputs of this folder.

terraform {
  required_version = "~> 1.17"

  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.29"
    }
    github = {
      source  = "integrations/github"
      version = "~> 6.13"
    }
    random = {
      source  = "hashicorp/random"
      version = "~> 3.7"
    }
  }

  # The state is in a private R2 bucket. It holds secrets in plain text, so it
  # must never be in git. The `skip_` and `use_path_style` settings are the
  # ones that Cloudflare lists for R2:
  # https://developers.cloudflare.com/terraform/advanced-topics/remote-backend/
  # infra/tf.sh sets the address of the bucket and the credentials.
  backend "s3" {
    bucket = "portfolio-v4-tfstate"
    key    = "account.tfstate"
    region = "auto"

    skip_credentials_validation = true
    skip_metadata_api_check     = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true
    use_path_style              = true

    # Stops two runs from writing the state at the same time.
    use_lockfile = true
  }
}

# Reads CLOUDFLARE_API_TOKEN: the setup token of infra/.env.
provider "cloudflare" {}

# Reads GITHUB_TOKEN. infra/tf.sh takes it from `gh auth token`.
provider "github" {
  owner = var.github_owner
}

# ---------------------------------------------------------------------------
# The state bucket

# Terraform cannot create the bucket that holds its own state, so the bucket
# exists before the first run (see "Hosting" in the README). This block makes
# Terraform take it over. The name is the same as in the two `backend` blocks.
import {
  to = cloudflare_r2_bucket.state
  id = "${var.account_id}/portfolio-v4-tfstate/default"
}

resource "cloudflare_r2_bucket" "state" {
  account_id = var.account_id
  name       = "portfolio-v4-tfstate"
}

# ---------------------------------------------------------------------------
# The token of CI

# Cloudflare names each permission with an id. These two look the ids up by
# name. The API wants the name URL-encoded.
data "cloudflare_account_api_token_permission_groups_list" "workers_scripts_write" {
  account_id = var.account_id
  name       = replace("Workers Scripts Write", " ", "%20")
}

data "cloudflare_account_api_token_permission_groups_list" "bucket_item_write" {
  account_id = var.account_id
  name       = replace("Workers R2 Storage Bucket Item Write", " ", "%20")
}

# CI may do two things with this token: publish the Worker, and read and write
# the objects of the state bucket. It cannot create tokens or touch any other
# bucket.
resource "cloudflare_account_token" "ci" {
  account_id = var.account_id
  name       = "portfolio-v4 CI deploy"

  policies = [
    {
      effect = "allow"
      permission_groups = [{
        id = data.cloudflare_account_api_token_permission_groups_list.workers_scripts_write.result[0].id
      }]
      resources = jsonencode({
        "com.cloudflare.api.account.${var.account_id}" = "*"
      })
    },
    {
      effect = "allow"
      permission_groups = [{
        id = data.cloudflare_account_api_token_permission_groups_list.bucket_item_write.result[0].id
      }]
      resources = jsonencode({
        "com.cloudflare.edge.r2.bucket.${var.account_id}_default_${cloudflare_r2_bucket.state.name}" = "*"
      })
    },
  ]
}

# ---------------------------------------------------------------------------
# The secrets of the Worker

# The key of the hash that hides visitor addresses in the store that counts the
# Ask AI questions. A new value only resets the counts.
resource "random_bytes" "ask_limit_secret" {
  length = 32
}

# ---------------------------------------------------------------------------
# What CI reads from the GitHub repository

locals {
  ci_secrets = {
    CLOUDFLARE_API_TOKEN  = cloudflare_account_token.ci.value
    CLOUDFLARE_ACCOUNT_ID = var.account_id
    # The token again, in the form that R2 takes as S3 credentials: the id of
    # the token, and the SHA-256 hash of its value.
    TF_STATE_ACCESS_KEY_ID     = cloudflare_account_token.ci.id
    TF_STATE_SECRET_ACCESS_KEY = sha256(cloudflare_account_token.ci.value)
  }
}

resource "github_actions_secret" "ci" {
  # The names only: a secret value cannot be the key of a resource.
  for_each = toset([
    "CLOUDFLARE_API_TOKEN",
    "CLOUDFLARE_ACCOUNT_ID",
    "TF_STATE_ACCESS_KEY_ID",
    "TF_STATE_SECRET_ACCESS_KEY",
  ])

  repository  = var.github_repository
  secret_name = each.key
  value       = local.ci_secrets[each.key]
}

# The switch of the deploy job: "true" turns it on.
resource "github_actions_variable" "cloudflare_deploy" {
  repository    = var.github_repository
  variable_name = "CLOUDFLARE_DEPLOY"
  value         = tostring(var.ci_deploy_enabled)
}

# The build puts this id into the pages. GitHub refuses an empty variable, so
# without an id the variable does not exist.
resource "github_actions_variable" "ga_measurement_id" {
  count = var.ga_measurement_id == "" ? 0 : 1

  repository    = var.github_repository
  variable_name = "GA_MEASUREMENT_ID"
  value         = var.ga_measurement_id
}
