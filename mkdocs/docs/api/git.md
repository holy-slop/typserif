# Git

Keys with the `git` scope can import repositories and sync projects that are linked to one. An administrator has to turn this on first, see [API access](../admin/api.md#permissions), and Git sync has to be on for the server.

Connect your Git account in the web app before you use these endpoints. The API never takes or returns tokens or private keys.

| Method | Endpoint | What it does |
|---|---|---|
| `POST` | `/v1/git/import` | Create a project from a repository. |
| `GET` | `/v1/projects/{id}/git/changes` | Changes here and in the repository since the last sync. |
| `POST` | `/v1/projects/{id}/git/pull` | Bring in new commits. |
| `POST` | `/v1/projects/{id}/git/push` | Commit and push your changes. |

You need to be allowed to edit the project.

## Importing

```json
{ "name": "thesis", "repo_url": "https://github.com/alice/thesis", "branch": "main" }
```

Optional fields are `folder_id`, `folder` to use one folder of the repository, and `excluded_paths`. SSH addresses also need `host_key`, the public key line of the server. The answer is the new project.

## Pulling

Send `{}`. A version of the project is saved first. If a file changed on both sides, nothing is pulled: `applied` is `false` and `conflicts` lists the files. Send `resolution` to decide:

- `keep_repository` uses the files from the repository.
- `keep_mine` keeps the files in the project.

## Pushing

```json
{ "message": "Update the introduction", "paths": ["chapters/intro.typ"] }
```

`message` is required. Without `paths`, every change is pushed. The answer has the `commit` and the `pushed` files. If the repository has new commits you get `409`; pull first.
