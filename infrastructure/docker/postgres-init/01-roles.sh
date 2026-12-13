#!/bin/bash
# Creates database roles only. No tables: the schema is owned by SQLx migrations in
# backend/migrations/ (applied by `homepaginator-api migrate` as the owner role).
#   homepaginator_owner — owns the schema, runs migrations (DDL)
#   homepaginator_app   — runtime role for the Rust API (DML only; grants come from migrations)
set -euo pipefail
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" <<SQL
CREATE ROLE homepaginator_owner LOGIN PASSWORD '${HP_OWNER_PASSWORD}' CREATEDB;
CREATE ROLE homepaginator_app LOGIN PASSWORD '${HP_APP_PASSWORD}';
GRANT homepaginator_app TO homepaginator_owner;
ALTER DATABASE homepaginator OWNER TO homepaginator_owner;
ALTER SCHEMA public OWNER TO homepaginator_owner;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO homepaginator_app;
SQL
