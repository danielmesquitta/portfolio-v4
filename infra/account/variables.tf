# infra/tf.sh sets the first three from infra/.env.

variable "account_id" {
  description = "The id of the Cloudflare account."
  type        = string
}

variable "openai_api_key" {
  description = "The key of the Ask AI chat on the deployed site."
  type        = string
  sensitive   = true
}

variable "ga_measurement_id" {
  description = "The Google Analytics id (G-...). Empty means no analytics."
  type        = string
  default     = ""
}

variable "github_owner" {
  description = "The GitHub account that owns the repository."
  type        = string
  default     = "danielmesquitta"
}

variable "github_repository" {
  description = "The GitHub repository whose CI deploys the site."
  type        = string
  default     = "portfolio-v4"
}

variable "ci_deploy_enabled" {
  description = "Whether the deploy job of CI runs. Turn it off with `-var ci_deploy_enabled=false`."
  type        = bool
  default     = true
}
