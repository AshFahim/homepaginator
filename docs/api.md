# API

Base path `/api/v1`. JSON everywhere. The generated OpenAPI document is served at
`GET /api/v1/openapi.json` (utoipa).

Authentication: `Authorization: Bearer <session token>` (issued by `/auth/register` or
`/auth/login`). Browsers never hold the token; the SvelteKit BFF forwards it.

Errors always use:

```json
{ "error": { "code": "revision_mismatch", "message": "…", "details": { "current_revision": 7 }, "request_id": "…" } }
```

| Status | Typical codes |
|---|---|
| 401 | `unauthenticated`, `invalid_credentials` |
| 404 | `not_found` (also returned for resources owned by someone else) |
| 409 | `revision_mismatch`, `username_taken`, `email_taken`, `slug_taken`, `homepage_archived` |
| 413 | `payload_too_large` |
| 415 | `unsupported_media_type` |
| 422 | `validation_failed` — `details` is a list of `{ path, code, message }` with JSON Pointer paths |
| 428 | `precondition_required` (missing `If-Match` on draft saves) |
| 429 | `rate_limited` (+ `Retry-After`) |

## Endpoints

| Method | Path | Notes |
|---|---|---|
| POST | `/auth/register` | `{ email, password, username, display_name }` → session |
| POST | `/auth/login` | `{ email, password }` → session (same error for unknown email and wrong password) |
| POST | `/auth/logout` | revokes the current session |
| GET | `/auth/me` | current user |
| POST | `/auth/password` | `{ current_password, new_password }`; revokes other sessions |
| GET/PATCH/DELETE | `/users/me` | profile; delete requires `{ password }` |
| GET | `/users/me/preferences` | allowlisted keys only |
| PUT | `/users/me/preferences/{key}` | `{ value }` |
| GET/POST | `/homepages` | keyset pagination: `?limit=&cursor=`; POST `{ name, description?, starter? }` |
| GET/PATCH/DELETE | `/homepages/{id}` | PATCH: `name`, `description`, `slug`, `visibility`, `archived`, `is_default: true` |
| POST | `/homepages/{id}/duplicate` | `{ name? }` |
| GET | `/homepages/{id}/configuration` | draft + `draft_revision` (+ `ETag`) |
| PUT | `/homepages/{id}/configuration` | body = document; requires `If-Match: "<revision>"` |
| POST | `/homepages/{id}/preview` | short-lived sandbox preview token |
| POST | `/homepages/{id}/publish` | `{ expected_revision? }` |
| POST | `/homepages/{id}/unpublish` | |
| GET | `/homepages/{id}/versions` | |
| GET | `/homepages/{id}/versions/{version_id}` | version configuration |
| POST | `/homepages/{id}/versions/{version_id}/restore` | copies into the draft |
| GET | `/templates`, `/templates/{id}` | `?category=` |
| POST | `/homepages/from-template/{template_id}` | `{ name? }` |
| POST | `/assets/upload` | multipart `file` (PNG/JPEG/WebP/GIF ≤ 10 MiB; re-encoded) |
| GET | `/assets` | `?kind=upload|favicon` |
| DELETE | `/assets/{id}` | |
| POST | `/assets/favicon` | `{ url }` — fetched via the SSRF-safe client |
| GET | `/public/users/{username}` | published default homepage (ETag, `noindex` header for unlisted) |
| GET | `/public/homepages/{slug}` | published homepage by custom slug |
| GET | `/public/weather` | `?latitude=&longitude=&units=` (Open-Meteo, cached 15 min) |

Outside `/api/v1`: `GET /health/live`, `GET /health/ready` (DB + all migrations applied),
`GET /sandbox/v/{version_id}/{component_id}`, `GET /sandbox/preview/{token}/{component_id}`
(sandbox host only), `GET /assets/{id}[/w/{640|1280}]` (asset host only).

The homepage configuration document (schema version 1) is documented in
`docs/configuration.md` and pinned by the fixtures in
`shared/schemas/fixtures/`.
