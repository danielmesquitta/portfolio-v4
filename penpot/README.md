# Penpot for the portfolio design

[Penpot](https://penpot.app) is an open-source design tool. This folder runs it on your
machine with Docker, so the site design can be made and reviewed before any code is written.

Penpot includes an MCP server. MCP (Model Context Protocol) lets an agent, such as Claude Code
or Codex, call tools on another program. With it, an agent can read and edit the design file.

## Commands

Run these from the repository root.

| Command            | What it does                                                    |
| ------------------ | --------------------------------------------------------------- |
| `make penpot-up`   | Starts Penpot at <http://localhost:9001>. Creates `penpot/.env`. |
| `make penpot-down` | Stops Penpot. The designs stay in Docker volumes.               |
| `make penpot-logs` | Follows the logs.                                               |
| `make penpot-mcp`  | Registers the MCP server in Claude Code and Codex.              |
| `make penpot-backup` | Saves all Penpot data to `penpot/backups/`.                   |
| `make penpot-restore BACKUP=penpot/backups/<name>` | Replaces all Penpot data with a backup. |

## First setup

1. Start Penpot: `make penpot-up`. The first start takes about a minute.
2. Open <http://localhost:9001> and create an account. Email verification is off, so any
   address works. Penpot sends no real email: sent messages appear at <http://localhost:8025>.
3. Create the MCP key: open **Your account → Integrations → MCP Server**, switch **Status**
   on, and copy the key. Penpot shows the key only once.
4. Open `penpot/.env` and paste the key after `PENPOT_MCP_KEY=`.
5. Run `make penpot-mcp`.
6. Start a new agent session. An agent loads MCP servers only when its session starts.

## Each time an agent works on the design

1. Run `make penpot-up` if Penpot is not running.
2. Open the design file in the browser.
3. Click **File → MCP Server → Connect**.
4. Keep that tab open and visible. If the browser puts the tab to sleep, the agent loses the
   connection. In Chrome, pin the tab or add `localhost` to "Always keep these sites active".

Only one tab can be connected at a time. Claude Code and Codex share that tab, so do not let
both edit the file at the same moment.

## The agent's tools

| Tool                  | What it does                                               |
| --------------------- | ---------------------------------------------------------- |
| `execute_code`        | Runs JavaScript against the Penpot plugin API in the file. |
| `high_level_overview` | Describes the open file: pages, boards, components.        |
| `penpot_api_info`     | Returns the plugin API documentation.                      |
| `export_shape`        | Renders a shape or board as an image.                      |

The server runs in a container, so it cannot read image files from your disk. To add an
image, the agent uses `penpot.uploadMediaUrl(name, url)` with a public URL.

## Where the settings are stored

- `penpot/.env`: the Penpot version, the secret key, and the MCP key. Git ignores this file.
- Claude Code: `~/.claude.json`, under this project (local scope).
- Codex: `~/.codex/config.toml`, under `[mcp_servers.penpot]`.

The MCP key is part of the server URL, so the two agent files hold it as plain text. Penpot
listens on `127.0.0.1` only, which means other machines cannot use the key.

## Common problems

- **The agent reports an authentication error.** The MCP key expired or you regenerated it.
  Create a new key (step 3), update `penpot/.env`, and run `make penpot-mcp` again.
- **The agent has no Penpot tools.** Start a new session after `make penpot-mcp`. Check with
  `claude mcp list` or `codex mcp list`.
- **The tools exist but every call fails.** No tab is connected. Follow "Each time an agent
  works on the design".

## Back up and restore

Penpot keeps its data in two Docker volumes:

- `penpot_penpot_postgres_v15`: the database. It holds the design files, pages, components,
  tokens, and your account.
- `penpot_penpot_assets`: the uploaded images and fonts.

`docker compose down -v` deletes both volumes, so do not add `-v`.

### Save a backup

```sh
make penpot-backup
```

Penpot must be running. The command creates one folder per backup, named by date and time:

```
penpot/backups/2026-11-28_134804/
  db.dump              the database (pg_dump, custom format)
  assets.tar.gz        the uploaded images and fonts
  penpot-version.txt   the Penpot version that made the backup
```

Git ignores `penpot/backups/`. Do not commit a backup: the database holds your account email,
your password hash, and your access keys.

The backups are on the same disk as the project. To survive a disk failure, copy the folder
to another disk or to cloud storage.

### Load a backup

```sh
make penpot-restore BACKUP=penpot/backups/2026-11-28_134804
```

This deletes the current Penpot data and loads the backup. It asks you to type `yes` first.
Add `YES=1` to skip the question.

It also works when no Penpot data exists, for example on a new machine or after someone
deleted the containers and the volumes. You need this repository, Docker, and the backup
folder. The command starts the database, loads the backup, and starts the other services.

After a restore:

1. Open <http://localhost:9001> and log in with the same email and password as before.
2. If the agent reports an authentication error, create a new MCP key (see "First setup",
   steps 3 to 5). This can happen when `penpot/.env` was created again, because a new
   `PENPOT_SECRET_KEY` makes the old logins and keys invalid.
3. Open the design file and click **File → MCP Server → Connect** again.

Load a backup with the Penpot version that made it, or a newer one. An older Penpot cannot
read the database of a newer one.

### A second copy: the `.penpot` file

In Penpot, select the file on the dashboard and choose **Export**. Save the `.penpot` file in
`design/`. This file holds one design file only, without your account, and any Penpot
installation can import it. Keep it as a second copy next to the backups.

## Upgrade

1. Change `PENPOT_VERSION` in `penpot/.env` and in `penpot/.env.example`.
2. Download the compose file for that tag and apply the changes listed at the top of
   `docker-compose.yaml` again.
3. Run `make penpot-up`.

## Fallback: local MCP mode

Use this only if the built-in server blocks the work, for example when the agent needs to
save exports to disk or import local image files.

1. Run `npx -y @penpot/mcp@stable`.
2. In Penpot, open **Plugins**, load `http://localhost:4400/manifest.json`, and click
   "Connect to MCP server". Chrome may ask for permission to reach the local network.
3. Register `http://localhost:4401/mcp` as the server URL instead of the URL from
   `make penpot-mcp`.
