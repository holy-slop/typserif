# AI apps with Typserif MCP

[Typserif MCP](https://github.com/sudotea/typserif-mcp) connects AI apps such as Claude, ChatGPT, Codex and Gemini to your Typserif account. The app can then find, read, review, edit and compile your Typst and LaTeX documents, with the permissions you choose.

It is a separate program and uses the normal [API](../api/index.md). Typserif itself has no AI features, and nothing is connected until you do it. Your server needs Typserif 2.5.4 or later.

## Choose how to connect

| | On your computer | Through a shared server |
|---|---|---|
| Works with | Claude Code, Claude Desktop, Codex, the ChatGPT desktop app, Gemini CLI | The same apps, and ChatGPT, Claude and Gemini on the web |
| Set up by | You | [Whoever runs the server](../self-hosting/mcp.md) |
| Your key is kept | On your computer | Encrypted, in the app you connect |

## On your computer

1. Install it on Linux or macOS:

    ```bash
    curl -fsSL https://sudotea.dev/typserif-mcp/install.sh | sh
    ```

    On Windows, download the ZIP file from the [releases](https://github.com/sudotea/typserif-mcp/releases).

2. Connect it to your Typserif server, with your own address:

    ```bash
    typserif-mcp login https://typst.example.com
    ```

3. Open the page it shows, choose what the app may do, and enter the code from that page. Codes work once and expire after 10 minutes.

4. Add it to your AI app:

    === "Claude Code"

        ```bash
        claude mcp add --scope user typserif -- typserif-mcp
        ```

    === "Claude Desktop"

        Open **Settings > Developer > Edit Config** and add:

        ```json
        {
          "mcpServers": {
            "typserif": { "command": "typserif-mcp" }
          }
        }
        ```

        Then quit the app completely and open it again.

    === "Codex and ChatGPT desktop"

        Add this to `~/.codex/config.toml` and restart the app:

        ```toml
        [mcp_servers.typserif]
        command = "typserif-mcp"
        ```

    === "Gemini CLI"

        ```bash
        gemini mcp add --scope user typserif typserif-mcp
        ```

To try it, ask: "Use Typserif to show which account you are connected to."

### Several Typserif servers

Each login is saved as a profile. Log in once for each server and give it a name:

```bash
typserif-mcp login https://typst.example.com --profile work
typserif-mcp login http://localhost:3000 --profile home
```

The newest login is in use. Switch at any time:

```bash
typserif-mcp use work
```

Then restart your AI app, or reconnect the server in it. In Claude Code, use `/mcp`. You do not have to change the settings of the app.

| Command | What it does |
|---|---|
| `typserif-mcp profiles` | Shows every profile and marks the one in use |
| `typserif-mcp use <profile>` | Switches to a profile |
| `typserif-mcp logout <profile>` | Removes a profile from your computer |

To use several servers at the same time, add each one to your app under its own name, with a fixed profile:

```bash
claude mcp add --scope user typserif-work -- typserif-mcp --profile work
claude mcp add --scope user typserif-home -- typserif-mcp --profile home
```

`typserif-mcp use` does not change servers that were added with `--profile`.

## On the web

ChatGPT, Claude and Gemini on the web need a [shared server](../self-hosting/mcp.md) with a public HTTPS address. `localhost` and addresses inside your network do not work for them. The steps use `https://mcp.example.com/mcp`. Replace it with the address of your server.

These apps change often, so menu names may differ. The steps were checked in December 2026.

=== "Claude"

    On the Free plan you can add one custom connector.

    1. Open [claude.ai/customize/connectors](https://claude.ai/customize/connectors).
    2. Choose **Add**, then **Add custom connector**.
    3. Enter `https://mcp.example.com/mcp` and choose **Continue**.
    4. Under **Sign-in method**, choose **OAuth** and keep **Automatic registration (DCR)**. Then choose **Add**.
    5. Choose **Connect**. Follow **Open Typserif** on the page that opens, choose what Claude may do, and enter the code on the page.
    6. Turn the connector on in a conversation.

    The connector also works in the Claude apps where you use the same account. On Team and Enterprise plans, an owner adds it under **Organization settings > Connectors**, and each member signs in with their own Typserif account.

=== "ChatGPT"

    Your plan or workspace has to allow custom MCP servers.

    1. Open **Plugins**, choose the plus button, then **Add custom MCP server**.
    2. Enter a name and the server URL `https://mcp.example.com/mcp`.
    3. Choose **OAuth** for authentication and leave the client ID and secret empty.
    4. Confirm the warning and choose **Create as a plugin**.
    5. Install the plugin from your personal plugins and connect it.
    6. Follow **Open Typserif** on the page that opens, choose what ChatGPT may do, and enter the code on the page.
    7. In a chat, type `@` and choose the plugin.

    After you change what the key may do, refresh the plugin in its settings so ChatGPT loads the right tools.

=== "Gemini"

    Google limits custom apps to some personal accounts and countries.

    1. Open [gemini.google.com](https://gemini.google.com) and find **Connected Apps** in the settings.
    2. Choose **Add a custom app** and enter `https://mcp.example.com/mcp`.
    3. Sign in on the page that opens, with a code from Typserif.

    Developers report that Gemini sometimes does not finish signing in, even when the server works. If that happens, use Gemini CLI.

!!! warning "Always use sign-in or your own key"
    Do not choose **No authentication** together with a proxy that adds your key to every request. Anyone who finds the address could then use your documents with your key.

## A shared server in other apps

Claude Code, Codex and Gemini CLI can use the shared server too. Create a key for each app in **Settings → API Keys**, so you can turn one off without the others.

=== "Claude Code"

    ```bash
    claude mcp add --transport http typserif https://mcp.example.com/mcp \
      --header "Authorization: Bearer td_your_api_key_here"
    ```

=== "Codex and ChatGPT desktop"

    Put the key in the environment variable `TYPSERIF_API_KEY`, and add this to `~/.codex/config.toml`:

    ```toml
    [mcp_servers.typserif]
    url = "https://mcp.example.com/mcp"
    bearer_token_env_var = "TYPSERIF_API_KEY"
    ```

=== "Gemini CLI"

    ```bash
    gemini mcp add --scope user --transport http \
      --header "Authorization: Bearer td_your_api_key_here" \
      typserif https://mcp.example.com/mcp
    ```

    Keep `--scope user`. Without it, your key is saved in the folder you are in, where it could end up in a repository.

## What the app may do

| To let an app | Choose |
|---|---|
| Read documents and check them for errors | **Read** |
| See pages as images | **Render** |
| Comment and suggest changes that you decide on | **Read** and **Review** |
| Change text and create documents and projects | **Read** and **Edit** |
| Pull and push Git repositories | **Read** and **Git** |

**Review**, **Edit** and **Git** can only be chosen when an administrator [allows them](../admin/api.md#permissions). The app can never do more than you can do yourself.

!!! tip "Start with suggestions"
    Documents can contain text written to mislead an AI app. With **Review** instead of **Edit**, the app can only suggest changes, and you accept or reject each one. You can also limit it to chosen documents, projects and folders.

## While an app is working

- Changes appear in open documents at once and merge with what you are typing.
- From Typserif 2.5.4, the app shows next to the [people at the top of the editor](collaboration.md) while it edits.
- Comments, suggestions and saved versions show the name you gave the app.
- Ask the app to save a version before larger changes, so you can go back.

## Disconnecting

Delete the app's key in **Settings → API Keys**. It stops working right away. `typserif-mcp logout` also removes the profile in use from your computer. Add a name to remove another one.

## If something does not work

| Problem | What to do |
|---|---|
| Typserif could not be reached | Check the address, including `http://` or `https://`. A server on your own computer usually needs `http://localhost:3000`. |
| The key is refused | It was deleted or has expired. Run `typserif-mcp login` again, with `--profile <name>` if you have several profiles. |
| The app still uses the old server | Restart the app after `typserif-mcp use`. Check that its settings do not contain `--profile`, `TYPSERIF_PROFILE`, `TYPSERIF_URL` or `TYPSERIF_API_KEY`. |
| No profile is in use | Choose one with `typserif-mcp use <profile>`. `typserif-mcp profiles` shows their names. |
| Tools are missing | The key does not have that permission, or an administrator turned it off. Connect again with the permissions you need. |
| The app does not find `typserif-mcp` | Use the full path, such as `/home/alice/.local/bin/typserif-mcp`. |
| "This server does not allow signing in to this app" | Ask whoever runs the server to add the app's host to `MCP_SIGN_IN_HOSTS`. |
| Every app was disconnected | `MCP_SECRET` changed on the shared server. Connect the apps again. |
| `403` before any tool runs | The address is not in `MCP_ALLOWED_HOSTS` on the shared server, or a web page called it. |
| A web app cannot reach the server | The address is not public, or has no valid HTTPS certificate. |

## More about each app

- [Claude: add a connector that isn't in the directory](https://claude.com/docs/connectors/custom/add-unlisted)
- [Claude Code: MCP](https://code.claude.com/docs/en/mcp)
- [OpenAI: MCP in Codex and the ChatGPT desktop app](https://developers.openai.com/codex/mcp)
- [OpenAI: add a custom MCP server in ChatGPT](https://developers.openai.com/api/docs/guides/developer-mode)
- [Gemini CLI: MCP servers](https://github.com/google-gemini/gemini-cli/blob/main/docs/tools/mcp-server.md)
- [Gemini Apps: custom apps](https://support.google.com/gemini/answer/17209137)
