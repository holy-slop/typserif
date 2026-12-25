# Creating and editing

Keys with the `edit` scope can create documents and projects, change their text and manage files. An administrator has to turn this on first, see [API access](../admin/api.md#permissions). You need to be allowed to edit the item yourself.

| Method | Endpoint | What it does |
|---|---|---|
| `POST` | `/v1/documents` | Create a document. |
| `PATCH` | `/v1/documents/{id}/text` | Change parts of the text. |
| `PUT` | `/v1/documents/{id}/text` | Replace the whole text. |
| `POST` | `/v1/documents/{id}/versions` | Save a version, with an optional `label`. |
| `POST` | `/v1/documents/{id}/versions/{version_id}/restore` | Go back to a version. The current text is saved as a version first. |
| `POST` | `/v1/projects` | Create a project. |
| `PATCH` | `/v1/projects/{id}` | Choose the main file with `entrypoint`. |
| `POST` | `/v1/projects/{id}/versions` | Save a version of all files, with an optional `label`. |
| `POST` | `/v1/projects/{id}/versions/{version_id}/restore` | Go back to a version. The current files are saved as a version first. |
| `POST` | `/v1/projects/{id}/files` | Create a text file with `path` and `content`. |
| `PATCH` | `/v1/projects/{id}/files/{file_id}/text` | Change parts of a text file. |
| `PUT` | `/v1/projects/{id}/files/{file_id}/text` | Replace a text file. |
| `PATCH` | `/v1/projects/{id}/files/{file_id}` | Rename or move a file with `path`. |
| `DELETE` | `/v1/projects/{id}/files/{file_id}` | Delete a file. |
| `POST` | `/v1/projects/{id}/files/upload` | Upload files into a project. |
| `POST` | `/v1/files` | Upload files to the drive. |
| `POST` | `/v1/templates/create` | Create a document or project from a template. |

Changes merge into open documents, so people who are typing keep their work and see the change at once. Save a version first if you want an easy way back.

When a key changes text, its name appears next to the people at the top of the editor, with a cursor at the change. It stays there for about a minute after the last change.

## Creating a document

```json
{ "title": "Report", "folder_id": null, "language": "typst", "content": "= Report" }
```

Only `title` is required. `language` is `typst` or `latex`. The answer is the new document with its `id` and `hash`.

## Creating a project

```json
{ "name": "thesis", "folder_id": null, "language": "typst" }
```

Only `name` is required. The project starts with a main file. The answer is the new project with its `id` and `files`.

To start from a template, send `name` and `version` of the template to `/v1/templates/create`:

```json
{ "name": "charged-ieee", "version": "0.1.4", "title": "My paper", "kind": "project" }
```

`namespace` is `preview` unless you set it. `kind` is `document` or `project`; leave it out to use what suits the template. The answer has the `kind` and `id` of the new item.

## Uploading files

Uploads are sent as `multipart/form-data`, with one or more `file` parts:

```bash
curl -X POST https://typst.example.com/v1/projects/9c1e.../files/upload \
  -H "Authorization: Bearer $TYPSERIF_KEY" \
  -F folder=figures \
  -F file=@plot.png
```

- `folder` is optional and has to come before the files.
- ZIP files are unpacked, unless the administrator turned that off.
- If a file already exists at a path, nothing is stored and you get `409`. Add `?replace=true` to replace files. A version of the project is saved first.

`/v1/files` uploads to the drive. Add `?folder_id=` to choose a folder. Fonts go to your font library, and are listed under `font_families` in the answer.

## Deleting and renaming files

Project files have no trash. Before a file is deleted, a version of the project is saved, so you can restore it. Files above the administrator's size limit for versions are not part of it.

Both return the project's `entrypoint`, which changes when the main file is renamed or deleted.

## Changing parts of the text

```json
{
  "edits": [
    { "from": 2, "to": 8, "expected": "Report", "insert": "Annual report" }
  ]
}
```

- `from` and `to` are positions in the current text, counted in UTF-16 units. Add `"offsets": "utf8"` next to `edits` to count bytes instead.
- `expected` must be the text between them. Use an empty `expected` and the same `from` and `to` to insert.
- All positions refer to the text before any of the edits, and edits cannot overlap.
- If one edit does not fit, none are made.

## Replacing the whole text

```json
{ "content": "= Annual report", "base_hash": "5d41..." }
```

`base_hash` is the `hash` you got when reading the text: from `GET /v1/documents/{id}`, or `GET /v1/projects/{id}/files/{file_id}?format=json`. It is the SHA-256 of the text as UTF-8, in hexadecimal.

## Answers

Both ways of changing text return the new hash, which you can use for the next change:

```json
{ "id": "4b8d...", "hash": "9f86..." }
```

Line ends are stored as `\n`.

| Status | Meaning |
|---|---|
| `400 Bad Request` | The request is incomplete, or the item is a drawing. |
| `403 Forbidden` | The key lacks the scope, the scope is turned off, or your role does not allow it. |
| `409 Conflict` | The text changed since you read it. Read it again and retry. The answer has the current `hash`. Also returned when a project already has a file at that path. |
| `422 Unprocessable Content` | The virus scanner refused an upload. |
| `413 Payload Too Large` | The text would be larger than the administrator allows. |
| `429 Too Many Requests` | Too many requests or changes per minute. |
| `507 Insufficient Storage` | The storage quota is used up. |
