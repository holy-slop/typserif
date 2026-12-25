# Limits and Caching

## Limits

Administrators set the limits for each instance and can change them per account. The defaults are:

| Limit | Default |
|---|---|
| Requests per minute, per key | 60 |
| Keys per account | 10 |
| Requests per account per UTC day | Unlimited |

Your current limits, key usage and today's request count are shown in **Settings → API Keys**.

- The per-minute limit is a fixed 60-second window for each key. When it is reached, requests return `429` until the window resets.
- A key created with its own **Requests per minute** uses the lower of that value and the account limit.
- The daily quota counts requests across all of your keys. When it is reached, requests return `429` until the next UTC day.
- If an administrator turns off API access for your account, requests return `403` and new keys cannot be created.

## Usage statistics

**Settings → API Keys** shows your requests for the last hour, day, week or month, for all keys or one of them:

- **Requests** were accepted and count toward your daily quota.
- **Failed** requests were accepted but ended with an error, such as a document that does not compile.
- **Refused** requests were turned away first, for example by a rate limit, a missing scope or an unreadable request. They do not count toward the quota.
- **Average time** is how long the server took to answer.

For a week or a month you also see your most used endpoints. Times are in UTC. Requests with an unknown or deleted key are not counted.

## Caching

Render requests with identical code, format, page, scale and inline files from the same account are served from a cache for up to one hour, without recompiling. This applies to `POST /v1/render` and to the [Typst](typst.md) and [LaTeX](latex.md) endpoints. Check requests and renders of stored documents and projects are never cached. Cached responses still count toward your rate limit and daily quota.

!!! note
    The cache key does not include your uploaded account files. If you replace an uploaded file, a cached render of the same code can be returned for up to an hour. Change the code or send the file inline to get a fresh render.
