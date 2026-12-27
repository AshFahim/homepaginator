#!/usr/bin/env bash
# Logical backup of the database (custom format). Copy the result off-site (different
# provider/account) — e.g. `restic backup backups/` — and enable bucket versioning for assets.
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p backups
file="backups/homepaginator-$(date -u +%Y%m%dT%H%M%SZ).dump"
docker compose exec -T postgres pg_dump -U postgres --format=custom homepaginator > "$file"
echo "Wrote $file ($(du -h "$file" | cut -f1))"
# Keep the 14 most recent local dumps.
ls -1t backups/*.dump | tail -n +15 | xargs -r rm --
