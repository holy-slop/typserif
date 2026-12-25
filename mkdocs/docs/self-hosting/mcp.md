# Typserif MCP server

[Typserif MCP](https://github.com/sudotea/typserif-mcp) lets AI apps work with Typserif. People can [run it on their own computer](../guide/mcp.md#on-your-computer) without any work from you. Run a shared server when people want to use ChatGPT, Claude or Gemini on the web.

## Before you start

- Typserif 2.5.4 or later.
- A separate domain with HTTPS, such as `mcp.example.com`, that is reachable from the internet. Web apps connect from their own servers.
- The permissions you want to allow, in **Site Settings → API Access**. Keys can only read and render until you [turn on more](../admin/api.md#permissions).

## Install

```bash
mkdir typserif-mcp && cd typserif-mcp
curl -fsSLO https://raw.githubusercontent.com/sudotea/typserif-mcp/main/docker-compose.yml
curl -fsSL -o .env https://raw.githubusercontent.com/sudotea/typserif-mcp/main/example.env
```

Fill in these lines in `.env`:

```bash
TYPSERIF_URL=https://typst.example.com
MCP_PUBLIC_URL=https://mcp.example.com
MCP_SECRET=
```

Set `MCP_SECRET` to the output of `openssl rand -hex 32`, then start the server:

```bash
docker compose up -d
```

It listens on `127.0.0.1:8080`. Send `mcp.example.com` to it with your [reverse proxy](reverse-proxy.md), which has to pass on the `Host` and `Authorization` headers. `https://mcp.example.com/health` answers `ok` when it works.

People then add `https://mcp.example.com/mcp` to their AI app and [sign in with a code](../guide/mcp.md#on-the-web).

!!! warning "Localhost inside Docker"
    In a container, `localhost` is the container itself. If Typserif runs on the same computer, set `TYPSERIF_URL` to an address the container can reach, and `TYPSERIF_PUBLIC_URL` to the address people use.

## Settings

| Variable | Default | What it does |
|---|---|---|
| `TYPSERIF_URL` | | Address of your Typserif server, as seen from the container. |
| `TYPSERIF_PUBLIC_URL` | `TYPSERIF_URL` | Address people use for Typserif, if the one above only works inside your network. |
| `MCP_PUBLIC_URL`, `MCP_SECRET` | | Let people sign in from web apps. Set both or neither. |
| `MCP_SIGN_IN_HOSTS` | | More app hosts people may sign in from, besides ChatGPT, Claude and Gemini. |
| `MCP_SCOPES` | all | Permissions to offer, such as `read,review`. Keys cannot use more than this. |

The [README](https://github.com/sudotea/typserif-mcp#settings) lists every setting.

## Security

- Everyone uses their own Typserif account and key. The server does not store keys.
- Keep `MCP_SECRET` private, and keep it the same. Changing it disconnects every app.
- Never put a proxy in front that adds one key to every request. Anyone who finds the address could then use it.
- Changes are in the [audit log](../admin/security.md) with the name of the key.

## Updating

```bash
docker compose pull
docker compose up -d
```
