#!/usr/bin/env bash
# Deploys IMAGE_TAG to this host. Order: backup check → pull → migrate (separate step) →
# start new app version → wait for readiness → smoke test.
#   IMAGE_TAG=sha-abc123 ./infrastructure/scripts/deploy.sh [--dry-run]
set -euo pipefail
cd "$(dirname "$0")/../.."
DRY=${1:-}
: "${IMAGE_TAG:?set IMAGE_TAG}"
: "${APP_DOMAIN:?set APP_DOMAIN}"
COMPOSE=(docker compose -f docker-compose.yml -f docker-compose.prod.yml --profile app)
run() { echo "+ $*"; [[ "$DRY" == "--dry-run" ]] || "$@"; }

latest_backup=$(ls -1t backups/*.dump 2>/dev/null | head -1 || true)
if [[ -z "$latest_backup" || $(find "$latest_backup" -mmin +1440 | wc -l) -gt 0 ]]; then
	echo "No backup from the last 24 h — taking one first."
	run ./infrastructure/scripts/backup.sh
fi

run "${COMPOSE[@]}" pull api frontend migrate
# Migrations run as their own step with the owner role; the old app keeps serving meanwhile.
run "${COMPOSE[@]}" run --rm migrate
run "${COMPOSE[@]}" up -d --no-deps api frontend caddy

if [[ "$DRY" != "--dry-run" ]]; then
	for i in $(seq 1 60); do
		if "${COMPOSE[@]}" exec -T api homepaginator-api healthcheck >/dev/null 2>&1; then break; fi
		[[ $i == 60 ]] && { echo "API did not become ready"; exit 1; }
		sleep 2
	done
	curl -fsS -o /dev/null "https://${APP_DOMAIN}/" || { echo "Smoke test failed"; exit 1; }
	echo "$(date -u +%FT%TZ) deployed ${IMAGE_TAG}" >> deploy.log
fi
echo "Deployed ${IMAGE_TAG}"
