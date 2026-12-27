# Architecture

Modular monolith: one SvelteKit app, one Rust API, PostgreSQL, object storage.

```text
Browser ──HTTPS──► Caddy ─┬─► app domain ─► SvelteKit (adapter-node)
                          │                 ├─ dashboard / editor / public homepages (SSR)
                          │                 └─ BFF: session cookie → Bearer token ─┐
                          ├─► sandbox domain ─► Rust API /sandbox/* (custom HTML)  │
                          └─► asset domain   ─► Rust API /assets/*  (images)        │
                                                                                   ▼
                                        Rust API (Axum, internal network) ──► PostgreSQL
                                                                           └─► S3 / R2 / local disk
```

## Components

| Part | Responsibility |
|---|---|
| `frontend/` (SvelteKit 3, Svelte 5) | Server-side rendering, the BFF (owns the HttpOnly session cookie and calls the API server-to-server), dashboard, visual editor, public renderer. Never talks to PostgreSQL. |
| `backend/` (Rust, Axum 0.8, SQLx 0.8) | All business rules, validation, authorization and data access. Layers: `routes → handlers → services → repositories`. |
| `backend/migrations/` | SQLx migrations — the only schema authority. Applied by `homepaginator-api migrate` as a separate deploy step. |
| `shared/schemas/fixtures/` | Configuration contract: valid/invalid documents run through **both** the Rust validator and the frontend Zod schema. |

## Key flows

**Authentication.** Email + password (Argon2id). Login/registration are SvelteKit form
actions that call the API; the API returns an opaque 256-bit session token (stored hashed).
SvelteKit stores it in an `HttpOnly`, `SameSite=Lax` cookie (`__Host-` prefixed on HTTPS)
and forwards it as `Authorization: Bearer` on server-side calls. Browser-side calls (autosave,
uploads) go to the same-origin `/api/*` proxy, which attaches the token and only forwards an
allowlist of paths.

**Editing.** The editor holds an immutable document (`$state.raw`). Every change is a pure
command (`#lib/editor/commands.ts`); history stores document snapshots. Drag-and-drop
(`svelte-dnd-action`, isolated in `#lib/editor/dnd.ts`) only produces transient previews;
a drop becomes exactly one command. Autosave debounces (1 s, max 10 s), keeps one request in
flight and sends `If-Match: "<draft_revision>"`; the API answers `409 revision_mismatch` when
another tab saved first, and the editor offers *load latest / keep mine / save as copy*.
Unsaved work is mirrored to IndexedDB for crash recovery.

**Publishing.** `POST /publish` (one transaction, row lock) re-validates the draft, inserts an
immutable `homepage_versions` row, copies it to `published_configuration`, and invalidates the
public cache. Drafts never affect the public page until the next publish. Restore copies a
version into the draft only.

**Public pages.** `/u/{username}` (default homepage) and `/p/{slug}` are server-rendered with
`csr = false`: no framework JavaScript is shipped. A 2.4 KB enhancer keeps clocks/dates live
and loads weather. The API serves pre-serialised JSON from an in-process cache (TTL 30 s,
single-flight loading, commit-time invalidation) with ETags; SvelteKit answers conditional
requests with `304`. Private pages are 404 even with the URL; unlisted pages are `noindex`.

**Custom HTML/CSS.** HTML+CSS only (no JavaScript). Sanitised server-side (ammonia allowlist;
CSS re-serialised by a tokenizer-based filter that rejects remote URLs, `@import`, `expression()`,
fixed positioning…), stored sanitised, re-sanitised on render, and served only from the sandbox
origin with `sandbox` + a strict CSP. The app embeds it with
`<iframe sandbox="allow-popups allow-popups-to-escape-sandbox">`. Drafts use signed 10-minute
preview tokens.

## Editor ↔ renderer separation

`#lib/renderer` and `#lib/widgets` never import `#lib/editor`. The editor renders the canvas
with the real renderer and passes optional wrapper snippets (selection frames, drop zones).
The renderer uses CSS container queries, so the editor's desktop/tablet/mobile previews match
real devices. `scripts/check-public-bundle.mjs` fails the build if editor, DnD, Monaco or form
code reaches a public page.
