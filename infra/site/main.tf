# One deploy of the site: the Worker, its code, its files, and its secrets.
# `make deploy` applies it, on a developer machine and in CI. It needs the
# files that `make build` and `make bundle` write to target/.
#
# The settings of the Worker are in worker/wrangler.jsonc, and this file reads
# them from there. So `make dev`, `make preview`, and the browser tests run
# with the same values as production.

terraform {
  required_version = "~> 1.17"

  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.29"
    }
  }

  # The same bucket as infra/account, with a file of its own. See the comments
  # there.
  backend "s3" {
    bucket = "portfolio-v4-tfstate"
    key    = "site.tfstate"
    region = "auto"

    skip_credentials_validation = true
    skip_metadata_api_check     = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true
    use_path_style              = true
    use_lockfile                = true
  }
}

# Reads CLOUDFLARE_API_TOKEN: the token of CI, or the setup token of infra/.env.
provider "cloudflare" {}

variable "account_id" {
  description = "The id of the Cloudflare account. infra/tf.sh sets it."
  type        = string
}

# The outputs of infra/account: the two secrets of the Worker.
data "terraform_remote_state" "account" {
  backend = "s3"

  config = {
    bucket = "portfolio-v4-tfstate"
    key    = "account.tfstate"
    region = "auto"

    skip_credentials_validation = true
    skip_metadata_api_check     = true
    skip_region_validation      = true
    skip_requesting_account_id  = true
    skip_s3_checksum            = true
    use_path_style              = true
  }
}

locals {
  repository = "${path.module}/../.."

  # Terraform reads plain JSON only, so this removes the comment lines first.
  # That is why each comment in the file is on a line of its own.
  wrangler = jsondecode(replace(
    file("${local.repository}/worker/wrangler.jsonc"),
    "/(?m)^\\s*//.*$/",
    "",
  ))

  # What `make bundle` writes.
  # - worker/: the code, as wrangler would upload it: index.js and one
  #   WebAssembly file, whose name starts with a hash of its content.
  # - assets/: the files of target/site that Cloudflare publishes.
  bundle = "${local.repository}/target/deploy/worker"
  assets = "${local.repository}/target/deploy/assets"
  # No file yet means that `make bundle` did not run. `terraform validate`
  # must still pass then, so the name falls back to a file that does not exist.
  wasm = coalesce(one(fileset(local.bundle, "*.wasm")), "index_bg.wasm")

  secrets = data.terraform_remote_state.account.outputs
}

# The Worker itself: a name, and settings that hold for every version.
resource "cloudflare_worker" "site" {
  account_id = var.account_id
  name       = local.wrangler.name

  observability = {
    enabled = local.wrangler.observability.enabled
  }

  # The address <name>.<account>.workers.dev.
  subdomain = {
    enabled          = true
    previews_enabled = false
  }
}

# One upload of the code, the files, and the settings. Cloudflare never changes
# a version, so each change here creates a new one. The old versions stay.
resource "cloudflare_worker_version" "site" {
  account_id         = var.account_id
  worker_id          = cloudflare_worker.site.id
  compatibility_date = local.wrangler.compatibility_date
  main_module        = "index.js"

  modules = [
    {
      name         = "index.js"
      content_type = "application/javascript+module"
      content_file = "${local.bundle}/index.js"
    },
    {
      name         = local.wasm
      content_type = "application/wasm"
      content_file = "${local.bundle}/${local.wasm}"
    },
    # How long a browser may keep each file. Cloudflare wants this file as a
    # module with this exact name, not as one of the files it serves.
    {
      name         = "_headers"
      content_type = "text/plain"
      content_file = "${local.repository}/target/site/_headers"
    },
  ]

  assets = {
    directory = local.assets
    config = {
      html_handling      = local.wrangler.assets.html_handling
      not_found_handling = local.wrangler.assets.not_found_handling
      run_worker_first   = local.wrangler.assets.run_worker_first
    }
  }

  bindings = concat(
    # The store that counts the Ask AI questions. Its class exists on
    # Cloudflare since the first deploy, so no `migrations` block is here (see
    # "Hosting" in the README).
    [for binding in local.wrangler.durable_objects.bindings : {
      type       = "durable_object_namespace"
      name       = binding.name
      class_name = binding.class_name
    }],
    [for name, text in local.wrangler.vars : {
      type = "plain_text"
      name = name
      text = text
    }],
    [
      {
        type = "secret_text"
        name = "OPENAI_API_KEY"
        text = local.secrets.openai_api_key
      },
      {
        type = "secret_text"
        name = "ASK_LIMIT_SECRET"
        text = local.secrets.ask_limit_secret
      },
    ],
  )
}

# Makes the version live: all visitors get it.
resource "cloudflare_workers_deployment" "site" {
  account_id  = var.account_id
  script_name = cloudflare_worker.site.name
  strategy    = "percentage"

  versions = [{
    percentage = 100
    version_id = cloudflare_worker_version.site.id
  }]
}
