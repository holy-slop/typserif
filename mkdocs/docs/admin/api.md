# API access

The [API](../api/index.md) lets people's own programs and scripts turn Typst and LaTeX into PDFs and images, read their documents and, if you allow it, change them. **Site Settings → API Access** decides who can use it and how much.

## Default limits

These apply to every account without its own limits.

| Setting | Default | What it does |
|---|---|---|
| API access | On | Whether people can create API keys at all. |
| Rate limit | 60 | Requests per minute for each key. People can set a lower limit on their own keys. |
| Maximum keys | 10 | Keys each person can have. |
| Daily quota | 0 | Requests per person per day (UTC). `0` means no limit. |

## Permissions

Keys can only render and read until you turn these on. They apply to everyone, and take effect for existing keys at once.

| Setting | Default | What it does |
|---|---|---|
| Comments and suggestions | Off | Keys with the `review` scope can comment and suggest changes. See [Comments and suggestions](../api/review.md). |
| Editing | Off | Keys with the `edit` scope can create and change documents and projects, and upload and delete project files. See [Creating and editing](../api/editing.md). |
| Git | Off | Keys with the `git` scope can import repositories, and pull and push linked projects. The [Git](../api/git.md) settings of the server still apply. |
| Shared items | Off | People can make keys that also reach items other people shared with them. |
| Changes per minute | 30 | For each key, on top of the rate limit. |
| Largest text | 2 MB | The largest document or file a key may write. |

People choose the scopes when they create a key. A key can never do more than its owner could in the web app. Every change is in the audit log with the name of the key. Choose **Changes by API keys** there to see only these.

AI apps connected with [Typserif MCP](../guide/mcp.md) use these keys too, so the same settings decide what they may do.

## Limits for one person

The user list shows each account's access, limits, keys and requests today. **Edit limits** gives one person different limits and permissions. Leave a field empty to keep the default, or use **Reset to defaults**. Accounts with their own limits are marked **Custom**.
