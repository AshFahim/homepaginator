#!/usr/bin/env bash
# Restores a dump into a scratch database for restore drills (never over production):
#   ./infrastructure/scripts/restore.sh backups/homepaginator-....dump [target_db]
set -euo pipefail
cd "$(dirname "$0")/../.."
dump=${1:?path to .dump}
target=${2:-homepaginator_restore_drill}
docker compose exec -T postgres dropdb -U postgres --if-exists "$target"
docker compose exec -T postgres createdb -U postgres -O homepaginator_owner "$target"
docker compose exec -T postgres pg_restore -U postgres --no-owner --role=homepaginator_owner -d "$target" < "$dump"
docker compose exec -T postgres psql -U postgres -d "$target" -Atc \
	"SELECT 'migrations applied: ' || count(*) FROM _sqlx_migrations WHERE success"
echo "Restored into $target. Point a scratch API at it and run the smoke tests."
