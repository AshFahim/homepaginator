# Deployment

One Linux VPS with Docker Compose. Images: `api` (Rust; also runs migrations) and `web`
(SvelteKit adapter-node). Caddy terminates TLS for three hosts that must be **different
registrable domains**: app, sandbox (custom HTML) and assets.

## Configuration

Copy `.env.example` to `.env` on the host and set real secrets. Production-specific values are
set by `docker-compose.prod.yml` from `APP_DOMAIN`, `SANDBOX_DOMAIN`, `ASSET_DOMAIN` and
`IMAGE_TAG`. Use `STORAGE_BACKEND=s3` with R2/S3 credentials scoped to one bucket. Keep
`AUTH_RATE_LIMIT_PER_MINUTE=20` (or lower) in production.

## Deploy

```bash
IMAGE_TAG=sha-<commit> APP_DOMAIN=homepaginator.com SANDBOX_DOMAIN=… ASSET_DOMAIN=… \
  ./infrastructure/scripts/deploy.sh            # --dry-run to print the steps
```

Order: ensure a backup < 24 h old → pull images → **`migrate` as its own one-shot container
(owner role)** → start the new `api`/`frontend` → wait for `/health/ready` (fails while any
embedded migration is missing) → smoke test. Migrations follow expand/contract so the previous
version keeps working during the migrate step.

**Rollback:** redeploy the previous `IMAGE_TAG`. Do not run down migrations in production;
restore from backup for data problems.

## Backups

`infrastructure/scripts/backup.sh` writes `pg_dump --format=custom` files to `backups/`; ship
them off-site (e.g. restic to another provider) and enable versioning on the asset bucket.
Practise restores monthly with `infrastructure/scripts/restore.sh <dump>` (restores into a
scratch database and reports applied migrations).

## Hardening

Containers run as non-root with read-only filesystems, `no-new-privileges` and no capabilities.
Postgres and the API are not published on the host; only Caddy listens on 80/443. Firewall
everything except 22/80/443, use SSH keys only, keep time synced (session expiry), and monitor
`/health/ready`, disk usage and certificate renewal.
