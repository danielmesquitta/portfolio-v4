# infra/site reads these two and gives them to the Worker as secrets. So a
# deploy needs no copy of them: not in CI, and not on a developer machine.

output "openai_api_key" {
  description = "The key of the Ask AI chat."
  value       = var.openai_api_key
  sensitive   = true
}

output "ask_limit_secret" {
  description = "The key of the hash that hides visitor addresses."
  value       = random_bytes.ask_limit_secret.hex
  sensitive   = true
}
