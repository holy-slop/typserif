# API Overview

The Typserif API turns Typst and LaTeX into PDFs and images, and lets your own code read and change what is in your drive. Authenticate with an API key, send JSON, and receive the rendered file or the data you asked for.

## Endpoints

| Group | Endpoints | Page |
|---|---|---|
| Rendering | `POST /v1/render`, rendering stored documents and projects | [Typst documents](render.md) |
| | `POST /v1/typst/math`, `/v1/typst/snippet`, `/v1/typst/check` | [Typst formulas and snippets](typst.md) |
| | `POST /v1/latex/render`, `/v1/latex/math`, `/v1/latex/snippet`, `/v1/latex/check` | [LaTeX](latex.md) |
| Reading data | `GET /v1/me`, `/storage`, `/usage`, `/documents`, `/projects`, `/folders`, `/files`, `/starred`, `/teams` and more | [Read endpoints](read.md) |
| Changing data | Comments and suggestions on documents and projects | [Comments and suggestions](review.md) |
| | Creating documents and projects, changing text, uploading files, versions | [Creating and editing](editing.md) |
| | Importing, pulling and pushing Git repositories | [Git](git.md) |
| Desktop app | The sync API used by Typserif Desktop | [Desktop sync API](desktop.md) |

See [Examples](examples.md) for complete requests in several languages, and [Limits and caching](limits.md) for rate limits and the render cache.

## Output formats

| Output | Description |
|---|---|
| PDF | The full document with every page. |
| PNG | One page, the first by default, rendered at 144 pixels per inch (twice the page size in points). Use `scale` for a larger or smaller image. |
| SVG | One page as a vector image, the first by default. |
| HTML | Typst's HTML export of the document. Not available for LaTeX. |

Identical requests are served from a cache for up to an hour.

## Base URL

The API is served by your Typserif instance under `/v1`. For example, if Typserif runs at `https://typst.example.com`, the render endpoint is:

```text
https://typst.example.com/v1/render
```

## Authentication

Send your API key as a bearer token in the `Authorization` header of every request:

```http
Authorization: Bearer td_your_api_key_here
```

Create, regenerate and revoke keys in **Settings → API Keys**. The full key is shown only once, when it is created or regenerated.

### Connecting an app with a code

Apps can get a key without anyone copying it:

1. The app sends the user to `/connect` on your Typserif server. The user chooses what the app may do and gets a code such as `Y8AN-FSCD`.
2. The user enters the code in the app.
3. The app exchanges it, without an `Authorization` header:

```http
POST /v1/connect
Content-Type: application/json

{ "code": "Y8AN-FSCD" }
```

```json
{ "key": "td_...", "name": "Claude on my laptop", "username": "alice", "scopes": ["render", "read"], "expires_at": "2027-03-20 04:29:04" }
```

Codes work once and expire after 10 minutes. A wrong or old code returns `401`, and too many wrong codes from one address return `429`. The key is a normal API key: it is listed in **Settings → API Keys**, where the user can delete it.

[Typserif MCP](../guide/mcp.md) connects AI apps this way.

### Scopes and expiry

Each key has one or more scopes:

| Scope | Allows |
|---|---|
| `render` | Every endpoint under [Rendering](#endpoints). |
| `read` | Your account, storage and API usage, and listing and downloading your documents, projects, folders, files and more. See [Read endpoints](read.md). |
| `review` | Reading and adding comments and suggestions. See [Comments and suggestions](review.md). |
| `edit` | Creating documents and projects, changing text, uploading and deleting project files, and accepting or rejecting suggestions. See [Creating and editing](editing.md). |
| `git` | Importing repositories, and pulling and pushing linked projects. See [Git](git.md). |

`review`, `edit` and `git` can only be chosen when an administrator [allows them](../admin/api.md#permissions).

A request with a key that lacks the scope returns `403`. Keys can expire after a set number of days; an expired key returns `401`. Keys can also have their own rate limit, below the account limit.

### Choosing items

By default a key reaches everything in your own drive, and in the drives of your teams. You can change that when you create it:

- **Only chosen items:** the key reaches only the documents, projects and folders you pick, including what is inside the folders. Everything else returns `404`. New items can only be created in the chosen folders.
- **Shared items:** the key also reaches items other people shared with you, with the role they gave you. An administrator has to allow this. `GET /v1/shared` lists them. A public link alone does not count as shared.

A key for chosen items cannot use other files from your drive when compiling. Images and data files have to be in the project, attached to the document, or sent with the request. Fonts always work.

!!! danger "Keep keys secret"
    A key can read your account's uploaded files during compilation. Never put keys in client-side code that other people can see, and never commit them to version control. Regenerate a key immediately if it leaks.

## Team workspaces

Requests act on your personal drive by default. To work with a team's drive instead, send the team id in the `X-Workspace` header:

```http
X-Workspace: <team-id>
```

You must be a member of the team, and team spaces must be turned on for the server, otherwise the request returns `403`. `GET /v1/teams` lists the teams you belong to.

## Your files

Uploaded fonts, and uploaded files whose name appears in the code you send, are available inside that code. You can also send extra files with the request. See [Inline files](render.md#inline-files).
