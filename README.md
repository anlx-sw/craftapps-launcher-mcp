# CraftApps Launcher MCP

**The Craft App Suite on your own server: Docker, browser apps, MCP.**

This is `craftapps-launcher-mcp`, a fork of
[ArtCraft Launcher](https://github.com/storytold/craft-launcher) that runs the suite on a domain
instead of a desktop: everyone opens the installed Craft Apps in their browser, the administrator
installs and updates them from the server, and every app is reachable by Claude, Cursor, LM Studio
and other MCP clients through an access token.

## What this is

The upstream launcher is a desktop app: it downloads the right build for one machine and opens it
in a native window. This fork keeps the same UI and the same app catalogue, but moves the launcher
onto a server and serves each app's **WebAssembly build** to the browser — so a team needs no
installation at all, only a link.

Three things come with that:

- **Apps in the browser**, each installable as a PWA and openable in its own window.
- **One MCP endpoint per app**, with access tokens you hand out per client; each client gets its
  own work folder for the files it reads and writes.
- **An administrator** who signs in at `/admin/login` and decides which apps the server hosts and
  how long session files are kept.

The desktop launcher is unchanged and still documented upstream; this repository is about the
server.

## Features

- Every app's web build served from `/apps/<app>/`, installed from the app's own GitHub releases.
- Install, update, pause, cancel and remove apps from the server page.
- MCP servers at `/mcp/<app>`: one access token per client, optionally limited to chosen apps.
- OAuth for clients that expect it (claude.ai, Claude Desktop and mobile): discovery at
  `/.well-known/oauth-protected-resource`, `/oauth/authorize`, `/oauth/register`, `/oauth/token`.
- A work folder per client and app (`/work/<app>/<token-id>`) with quota, retention and a session
  limit; app CLIs run confined to it.
- Signed-in status and sign-out in the page; the administrator's password is static and comes from
  the environment (or Docker secrets).
- Files in a work folder can be downloaded from the MCP page and linked into a chat; the app tools
  can read files the client uploads.

## Quick start

```sh
cd packaging/docker
cp .env.example .env
# set DOMAIN and a long ARTCRAFT_ADMIN_PASSWORD, then:
docker compose up -d
```

Point `DOMAIN` at the machine's DNS and put it behind a TLS reverse proxy (Caddy file included,
`packaging/docker/Caddyfile`). Then:

1. Open `https://<DOMAIN>/admin/login` and sign in with `ARTCRAFT_ADMIN_USER` and
   `ARTCRAFT_ADMIN_PASSWORD`.
2. On the **Server** page, install the apps you want.
3. On the **MCP** page, create an access token per client and copy its value (it is shown once).

The detailed guide, including Coolify and the volumes, is in
[`packaging/docker/README.md`](packaging/docker/README.md).

## MCP

Each installed app answers at its own endpoint:

| Endpoint | Purpose |
|---|---|
| `POST /mcp/<app>` | The app's MCP server, authenticated with `Authorization: Bearer <token>` |
| `GET /mcp/<app>` | SSE stream, when the client prefers it |
| `/.well-known/oauth-protected-resource` | OAuth discovery, for clients that support it |

A token can be limited to a set of apps when it is created. Its work folder and quota are visible
on the MCP page; revoking a token ends its sessions and its folder.

Minimal client configuration (Claude Desktop, Cursor and most clients):

```json
{
  "mcpServers": {
    "deckcraft": {
      "url": "https://example.com/mcp/deckcraft",
      "headers": { "Authorization": "Bearer <token>" }
    }
  }
}
```

## Administration

The **Server** page lists every app the suite knows with its installed version and an
Install/Update button, plus pause, cancel and remove. It also carries the auto-update interval and
the maintenance switch. The **MCP** page holds the global MCP switch, the access tokens, retention,
quota and session limit, and the work folders with their files.

Both pages are reachable only after signing in; the browser's default page for everyone else is
the app grid.

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `ARTCRAFT_ADMIN_USER` | `admin` | The administrator's name |
| `ARTCRAFT_ADMIN_PASSWORD` | — | The administrator's password (at least 8 characters) |
| `ARTCRAFT_ADMIN_PASSWORD_FILE` | — | Read the password from a file instead (Docker secrets) |
| `ARTCRAFT_CHECK_MINUTES` | `30` | How often the server looks for new app releases |
| `ARTCRAFT_LISTEN` | `0.0.0.0:8080` | Address the server listens on |
| `ARTCRAFT_DATA_DIR` | `/data` | Installed apps and the MCP tokens |
| `ARTCRAFT_WORK_DIR` | `/work` | The client work folders |
| `ARTCRAFT_BUILDS_DIR` | `/builds` | Tool builds from source, when an app's release needs one |
| `ARTCRAFT_WEB_DIR` | next to the binary | The launcher's own web page |
| `ARTCRAFT_LAUNCHER_GITHUB_TOKEN` | — | Optional GitHub token, for 5000 API requests an hour instead of 60 |
| `ARTCRAFT_LOG` | `info` | Log filter (`RUST_LOG` also works) |

The three data volumes are the whole state; back them up together.

## Architecture

A Rust server (`apps/artcraft-launcher-server`, axum) serves the launcher's egui UI compiled to
WebAssembly, the installed apps' web builds, the MCP endpoints and the OAuth routes. Apps are
installed from their GitHub releases into `/data/apps/<app>/<version>-<n>/`; the MCP side keeps
tokens, sessions and work folders beside them. The container image is built by the `Dockerfile` in
this repository.

## How this fork is maintained

`main` is this fork: the upstream launcher with the hosted layer on top, kept as a small set of
commits.

1. the server crate,
2. the server state types in `crates/core`,
3. the web adapter (the browser build talks to the server),
4. the hosted pages in `crates/ui-egui/src/hosted/`,
5. documentation and packaging.

The `upstream` branch (and the upstream release tags) marks the release this fork is based on;
syncing to a newer one is a merge of `upstream` into `main`. The launcher UI hooks into upstream
files only inside `// hosted:begin` … `// hosted:end` blocks, so such a sync stays a merge of a few
hunks rather than of two UI trees. The crates, the binary and the Docker image keep their upstream
`artcraft-launcher-*` names, so the code reads the same as the upstream project.

## Security notes

- Serve it over HTTPS only: the sign-in page sends the administrator's password, and the session
  cookie is `Secure` when the server sees an `https` base URL.
- Give the administrator a long password; every wrong attempt costs a second.
- Treat access tokens like passwords: they are stored hashed and shown once, and each one should
  belong to one client.
- App tools run confined to the client's work folder; files outside it are not reachable.

## License and credits

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the ArtCraft Launcher contributors; required notices are in
[NOTICE](NOTICE).

The launcher is developed at [storytold/craft-launcher](https://github.com/storytold/craft-launcher).
The hosted server layer started in
[mccoy88f/craft-launcher-docker](https://github.com/mccoy88f/craft-launcher-docker) and has since
been carried onto upstream `v0.20.7` in this repository.
