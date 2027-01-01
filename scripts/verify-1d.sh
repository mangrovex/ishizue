#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Fresh lab: older registry tests publish tenant 1, so never run on populated registry.
bash scripts/verify-1c.sh
set -a
source ./.env
set +a
docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-oidc-test.sql
cargo test -p arum-api -- --ignored --test-threads=1
