# Comments and suggestions

Keys with the `review` scope can read, add and answer comments, and suggest changes that people accept or reject in the editor. An administrator has to turn this on first, see [API access](../admin/api.md#permissions).

Your role on the item still applies: you need to be allowed to suggest changes there. Everything a key adds is shown under your name with "via" and the key's name, and appears at once for people who have the document open.

| Method | Endpoint | What it does |
|---|---|---|
| `GET` | `/v1/documents/{id}/comments` | Comments and replies. Add `?status=open` or `?status=resolved`. |
| `POST` | `/v1/documents/{id}/comments` | Add a comment. |
| `GET` | `/v1/projects/{id}/comments` | Comments in every file of a project. |
| `POST` | `/v1/projects/{id}/files/{file_id}/comments` | Add a comment to a project file. |
| `POST` | `/v1/comments/{id}/replies` | Reply to a thread. |
| `PATCH` | `/v1/comments/{id}` | Change your comment with `content`, or a thread with `resolved`. |
| `DELETE` | `/v1/comments/{id}` | Delete your own comment. |
| `GET` | `/v1/documents/{id}/suggestions` | Suggestions. Add `?status=pending`, `accepted`, `rejected` or `withdrawn`. |
| `POST` | `/v1/documents/{id}/suggestions` | Suggest a change. |
| `GET` | `/v1/projects/{id}/suggestions` | Suggestions in every file of a project. |
| `POST` | `/v1/projects/{id}/files/{file_id}/suggestions` | Suggest a change to a project file. |
| `PATCH` | `/v1/suggestions/{id}` | Set `status`. `withdrawn` takes back your own suggestion. `accepted` and `rejected` need the `edit` scope. |

The `GET` endpoints also work with the `read` scope.

## Choosing the text

Say which text a comment or suggestion is about in one of two ways.

By quoting it:

```json
{ "quote": "the results are clear", "content": "Which results?" }
```

If the quote appears more than once, send a longer one or add `"occurrence": 2` for the second match.

By position:

```json
{ "from": 120, "to": 141, "expected": "the results are clear", "content": "Which results?" }
```

Positions count UTF-16 units from the start of the text, like JavaScript strings and the editor. Add `"offsets": "utf8"` to count bytes instead. `expected` must be the text at that position, so a comment never lands in the wrong place.

A comment without a quote or position is about the whole document.

## Suggesting a change

```json
{ "quote": "the results are clear", "replacement": "the results in Table 2 are clear", "note": "Say which results" }
```

To suggest new text without removing any, send the same `from` and `to` with an empty `expected`. Accepting a suggestion through the API also changes the text.

## Answers

Comments and suggestions have the fields described in [Read endpoints](read.md#comments-and-suggestions), and `via_key` with the name of the key that made them. Lists add `from` and `to`, the current position in UTF-16 units, or `null` when the text is gone.

| Status | Meaning |
|---|---|
| `400 Bad Request` | The request is incomplete, or the quote appears more than once. |
| `403 Forbidden` | The key lacks the scope, the scope is turned off, or your role does not allow it. |
| `409 Conflict` | The text was not found or has changed. The answer has the `hash` of the current text. Also returned when a suggestion was already handled. |
| `429 Too Many Requests` | Too many requests or changes per minute. |
