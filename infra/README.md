# Hosting

The site runs on Cloudflare Workers with static assets. Cloudflare serves the files of
`target/site`, and one Worker answers `/api/ask`. The free plan serves the files with no
request limit. The Worker's limits are in "Ask AI" in the root `README.md`.

[Terraform](https://developer.hashicorp.com/terraform) sets everything up and publishes the
site. Its files are in two folders:

| Folder | What it holds | Who applies it |
| ------ | ------------- | -------------- |
| `infra/account/` | The token that CI deploys with, the GitHub secrets and variables that CI reads, the secret `ASK_LIMIT_SECRET`, and the bucket for the Terraform state. | You, with `make infra-apply`, after a change in that folder. |
| `infra/site/` | The Worker, one version of it (code, files, settings, and the two secrets), and the deployment that makes the version live. | `make deploy`, on your machine and in CI. |

CI only applies `infra/site/`. So its token can publish the Worker and open the state
bucket, but it cannot create tokens or write GitHub secrets.

## Tools

- `deploy`, `infra-plan`, `infra-apply`, and `infra-check` need
  [Terraform](https://developer.hashicorp.com/terraform/install).
- The targets that run `wrangler` need Node: `worker-dev`, `preview`, `e2e`, `e2e-release`,
  `bundle`, and `deploy`. `npx` downloads the exact version that the `Makefile` names, so the
  project has no `package.json`.

## The Worker settings

`worker/wrangler.jsonc` holds the Worker settings. `wrangler` reads it for `make dev`,
`make preview`, and the browser tests. `infra/site/main.tf` reads the same values for
production. Terraform reads only plain JSON, so it removes the comment lines first. Keep each
comment in that file on its own line.

## Analytics

Cloudflare Web Analytics counts the visits, so the build has no analytics code. It is set up
in the Cloudflare dashboard with automatic setup: Cloudflare adds its script to each page of
`danielmesquitta.com` as the page passes through. The `workers.dev` address gets no script
and is not counted.

## The state

Terraform records what it created in a state file. The state holds secrets in plain text
(the OpenAI key, the CI token, and `ASK_LIMIT_SECRET`). So it lives in a private R2 bucket,
`portfolio-v4-tfstate`, and never in git.

## How a deploy works

`make deploy` runs three steps:

1. `make build` writes the release site to `target/site`.
2. `make bundle` writes what Cloudflare gets to `target/deploy`: the Worker code, as
   `wrangler deploy --dry-run` bundles it, and the site files without the `.br` and `.gz`
   copies.
3. `infra/tf.sh site apply` uploads a new version and makes it live. When nothing changed,
   Terraform does nothing.

The deploy job in `.github/workflows/ci.yml` runs `make deploy` when the checks pass on
`main`, on the 1st of each month, and when you start a run by hand. The monthly run keeps the
dates on the pages correct.

## Set it up once

You need Terraform, Node, and the GitHub CLI with a login (`gh auth login`).

1. In the Cloudflare dashboard, turn on R2. It asks for a payment method. The state is a few
   kilobytes, and the first 10 GB are free.
2. Create an API token for the setup: **My Profile** → **API Tokens** → **Create Custom
   Token**, with the account permissions "Workers Scripts: Edit", "Workers R2 Storage: Edit",
   and "Account API Tokens: Edit".
3. Copy `infra/.env.example` to `infra/.env` and fill in the values. Git ignores that file.
4. Create the state bucket by hand. Terraform cannot create the bucket that holds its own
   state. `make infra-apply` takes the bucket over later.

   ```sh
   cd worker && npx wrangler r2 bucket create portfolio-v4-tfstate
   ```

5. Run `make infra-apply`, then `make deploy`. Terraform shows each change and asks before it
   makes it. The site then answers at `portfolio-v4.<your subdomain>.workers.dev`.

### The first deploy on a new account

The Worker counts the Ask AI questions in a Durable Object. Cloudflare creates the class of
that object with a "migration", and one version cannot create the class and bind it at the
same time. So on a new Cloudflare account, the first deploy takes two steps:

1. In `infra/site/main.tf`, remove the `durable_object_namespace` binding, and add
   `migrations = { new_tag = "v1", new_sqlite_classes = ["AskLimiter"] }` to the version.
   Run `make deploy`.
2. Undo that change and run `make deploy` again.

On the current account the class already exists. A later change to the classes needs the
same two steps, with a new tag.

## Check a deploy

Replace `<site>` with the address of the site:

```sh
curl -sI -H 'Accept-Encoding: br' https://<site>/pkg/<a file>.wasm   # content-encoding: br, and one year in cache-control
curl -si https://<site>/pt/nada | head -1                            # 404
cd worker && npx wrangler tail --format json                         # the Worker log, live
```

Ask a few questions in the chat while `wrangler tail` runs. Each event shows the CPU time of
its request (`cpuTime`, in milliseconds). It must stay under 10 ms on the free plan. The
Worker's page in the Cloudflare dashboard shows the same number under "Metrics".
