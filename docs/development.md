# Development

Requirements: Docker + Compose, Rust 1.85 (`rust-toolchain.toml`), Node 22.17+, `sqlx-cli` 0.8
(`cargo install sqlx-cli --version '~0.8' --no-default-features --features postgres,rustls --locked`).

```bash
cp .env.example .env          # then replace every change-me value
docker compose up -d postgres # roles are created on first start

cd backend
echo "DATABASE_URL=$(grep ^MIGRATION_DATABASE_URL ../.env | cut -d= -f2-)" > .env   # sqlx tooling only
cargo run -- migrate          # apply migrations (owner role)
cargo run                     # API on 127.0.0.1:8080 (reads ../.env in debug builds)

cd ../frontend
npm ci
npm run dev                   # http://localhost:5173
```

Local origins: the app runs on `localhost`, the sandbox and assets on `127.0.0.1:8080`. They are
different *sites* to the browser, so the custom-HTML isolation is real in development too.

## Checks

```bash
# backend
cd backend && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test
sqlx migrate info && cargo sqlx prepare --check -- --all-targets
# frontend
cd frontend && npm run check && npm run lint && npx vitest run --project server && npm run build
npx playwright test           # needs Postgres + API running; starts the dev server itself
# public page budget (production build)
npm run build && PORT=4173 ORIGIN=http://localhost:4173 node build &
node scripts/check-public-bundle.mjs http://localhost:4173/u/<username>
```

Backend integration tests use `#[sqlx::test]` (a fresh, migrated database per test) and need
`DATABASE_URL` to point at a role that can create databases (the owner role in `backend/.env`).
Raise `AUTH_RATE_LIMIT_PER_MINUTE` in `.env` when running the E2E suite repeatedly.
