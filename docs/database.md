# Database

PostgreSQL 17. **SQLx migrations in `backend/migrations/` are the only schema authority**
(reversible `.up.sql`/`.down.sql` pairs). The API never applies migrations at startup; deploys run
`homepaginator-api migrate` with the owner role first.

## Roles

| Role | Used by | Privileges |
|---|---|---|
| `homepaginator_owner` | `migrate`, tests | owns the schema (DDL) |
| `homepaginator_app` | API server | DML on app tables; **no UPDATE on `homepage_versions`**; no DDL |

Roles are created by infrastructure (`infrastructure/docker/postgres-init/01-roles.sh`), grants by migrations.

## Tables

| Table | Purpose / notable constraints |
|---|---|
| `users` | email + Argon2id hash; lowercase-enforced `email`/`username` with partial unique indexes (`WHERE deleted_at IS NULL`); soft delete |
| `sessions` | SHA-256 of the opaque token (`uq_sessions_token_hash`), `last_seen_at` (idle timeout 24 h), `expires_at` (30 d) |
| `homepages` | `draft_configuration` + `draft_revision` (optimistic concurrency), `published_configuration` + `published_version_id`; `status` draft/published/archived, `visibility` public/unlisted/private; one default per user (`uq_homepages_user_default`); unique slug; size and schema-version CHECKs; `ck_homepages_published_requires_snapshot` |
| `homepage_versions` | immutable published snapshots, `uq_homepage_versions_homepage_number` |
| `templates` | gallery documents (seeded by `20261218152500_seed_templates`) |
| `homepage_assets` | upload metadata (binaries live in object storage), content-type/size CHECKs |
| `asset_deletions` | outbox of storage keys to delete (processed by the maintenance task) |
| `user_preferences` | small JSON values per allowlisted key |
| `homepage_analytics` | reserved for the later analytics phase (no UI yet) |

`updated_at` is maintained by the `set_updated_at()` trigger.

## Hot path

The public lookup is a single indexed join (`ix_homepages_public_default`, `uq_users_username`)
selecting only public fields. Dashboard lists use keyset pagination on `(updated_at, id)`.

## Workflow

```bash
cd backend
sqlx migrate add -r -t <name>        # write up + down SQL by hand
sqlx migrate run && sqlx migrate revert && sqlx migrate run
cargo sqlx prepare -- --all-targets  # refresh committed .sqlx/ query data
cargo test                           # includes tests/migrations.rs (round trip, grants, constraints)
```
