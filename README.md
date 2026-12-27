# Homepaginator

Design a personal browser start page in a drag-and-drop editor, publish it to your own URL,
and set it as your browser's homepage. No coding needed, though advanced users can add
sandboxed HTML/CSS blocks.

![A customized Homepaginator start page](docs/screenshots/public-homepage.jpg)

## Screenshots

### Your published start page

A customized homepage at `/u/{username}`: a live clock, today's weather and forecast, a
search bar, and shortcut groups, all on a custom gradient theme. Set it as your browser's
homepage and it's the first thing you see in every new tab.

<p align="center">
  <imh1{
  border: 2px red solid;
}

.box{
  width: 100vh;
  line-height:50px;
  background-color: green;
  text-align: center;
  opacity: 0%;
  transition: 1s ease;
}

.change{
  opacity: 100%;
}g src="docs/screenshots/public-homepage-mobile.jpg" alt="The same homepage on a phone" width="300">
</p>

The same page adapts to phones and tablets: groups reflow into fewer columns and each
section can be hidden per device.

### Visual editor

![The three-panel editor with a shortcut selected](docs/screenshots/editor.jpg)

Drag components from the library on the left onto the live canvas, select anything to edit it
in the properties panel on the right, and switch between desktop, tablet and mobile previews.
Changes save automatically.

### Publishing

![The publish dialog with the public link](docs/screenshots/publish-dialog.jpg)

One click publishes the draft as a new version and gives you the public link, with
instructions for setting it as your browser homepage.

### Dashboard and templates

![The homepage dashboard](docs/screenshots/dashboard.jpg)

![The template gallery](docs/screenshots/templates.jpg)

Manage several homepages (drafts, published, archived), pick which one appears at your
`/u/{username}` address, or start from a ready-made template.

## Features

- **Visual editor.** Three panels (component library, live canvas, properties). Drag and drop
  components, reorder and move items between sections, undo/redo, and preview at desktop,
  tablet and mobile sizes. Keyboard alternatives exist for every drag action.
- **Components.** Shortcuts and shortcut groups, search bar (Google, Bing, DuckDuckGo, Brave),
  clock, date, weather, text, images, bookmarks, dividers, spacers and custom HTML/CSS.
- **Themes.** Light, dark or system mode; solid, gradient or image backgrounds with blur and
  overlay; accent and text colours; self-hosted fonts; a contrast warning when text is hard to read.
- **Safe autosave.** Changes save automatically and are never silently lost. Edits from
  another tab are detected and you choose which version to keep. Unsaved work is recovered
  after a crash.
- **Publishing.** Publishing creates an immutable version; drafts never affect the live page
  until you publish again. Restore any earlier version. Pages can be public, unlisted
  (`noindex`) or private.
- **Fast public pages.** `/u/{username}` and `/p/{slug}` are server-rendered and ship about
  2.4 KB of JavaScript, with ETag caching.
- **Dashboard.** Manage homepages, start from templates, upload images, and manage your
  profile, password and account.

## Tech stack

| Layer | Technology |
|---|---|
| Frontend | SvelteKit 3, Svelte 5, TypeScript, Tailwind CSS 4, shadcn-svelte, Zod, Superforms, Monaco, svelte-dnd-action |
| Backend | Rust, Axum 0.8, Tokio, SQLx 0.8, Argon2, ammonia, utoipa (OpenAPI) |
| Data | PostgreSQL 17; S3-compatible storage (Cloudflare R2) or local disk for images |
| Migrations | SQLx (`backend/migrations/`), the only schema authority |
| Testing | `cargo test`, Vitest, Playwright, axe |
| Deployment | Docker, Docker Compose, Caddy, GitHub Actions |

## Architecture

```text
Browser ─► Caddy ─┬─ app domain ─────► SvelteKit (pages, editor, BFF session) ─► Rust API ─► PostgreSQL
                  ├─ sandbox domain ─► Rust API /sandbox (custom HTML only)              └► object storage
                  └─ asset domain ───► Rust API /assets  (images)
```

- The SvelteKit server holds the session in an HttpOnly cookie and calls the API
  server-to-server. Browsers never see session tokens or the API's address.
- Homepages are stored as validated, versioned JSON, never as HTML. The backend and frontend
  check the same shared fixtures (`shared/schemas/fixtures/`).
- Custom HTML/CSS is sanitised server-side and only rendered inside a script-free sandboxed
  iframe on a separate domain.

## Repository layout

```text
backend/         Rust API (routes → handlers → services → repositories), migrations, tests
frontend/        SvelteKit app: dashboard, editor (src/lib/editor), renderer (src/lib/renderer)
shared/schemas/  Configuration contract fixtures used by both test suites
infrastructure/  Dockerfiles, Caddyfile, Postgres role setup, deploy/backup/restore scripts
docs/            Architecture, API, configuration, database, development, deployment, decisions
```

## Quick start

Requirements: Docker, Rust 1.85, Node 22.17+, and `sqlx-cli` 0.8.

```bash
cp .env.example .env               # replace every change-me value
docker compose up -d postgres      # database on 127.0.0.1:55432

cd backend
echo "DATABASE_URL=$(grep ^MIGRATION_DATABASE_URL ../.env | cut -d= -f2-)" > .env
cargo run -- migrate               # apply migrations
cargo run                          # API on http://127.0.0.1:8080

cd ../frontend
npm ci
npm run dev                        # app on http://localhost:5173
```

Full setup details are in [docs/development.md](docs/development.md).

## Testing

```bash
cd backend  && cargo test                                   # unit + integration (real Postgres)
cd frontend && npm run check && npm run lint                # types, Prettier, ESLint
cd frontend && npx vitest run --project server              # unit, contract and SSR tests
cd frontend && npx playwright test                          # end-to-end (needs Postgres + API running)
```

## Deployment

Runs on a single Linux VPS with Docker Compose behind Caddy. The app, sandbox and asset hosts
must be different registrable domains. Migrations run as a separate step before each release:

```bash
IMAGE_TAG=sha-<commit> APP_DOMAIN=… SANDBOX_DOMAIN=… ASSET_DOMAIN=… ./infrastructure/scripts/deploy.sh
```

See [docs/deployment.md](docs/deployment.md) for configuration, backups and hardening.

## Documentation

- [Architecture](docs/architecture.md)
- [API](docs/api.md) (also served as OpenAPI at `/api/v1/openapi.json`)
- [Homepage configuration schema](docs/configuration.md)
- [Database](docs/database.md)
- [Development](docs/development.md)
- [Deployment](docs/deployment.md)
- [Decisions and deviations](docs/decisions.md)
