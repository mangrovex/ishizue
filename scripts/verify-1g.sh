#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1g.py
(cd apps/arum-web && npm ci && npm run build && npm test)
if [[ "${1:-}" == "--backend" ]]; then
  # Fresh lab: lab-up.sh first. F1F verifies old actions before workflow installation.
  set -a; source ./.env; set +a
  cargo run -p arum-persistence --bin migrate
  cargo run -p arum-persistence --bin install_application -- 1 101 applications/operations.json
  cargo run -p arum-persistence --bin install_application -- 2 102 applications/operations.json
  bash scripts/verify-1d.sh
  cargo run -p arum-persistence --bin install_workflow -- 1 101 workflows/operations-approval.json
  docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-workflow-lab.sql
  cargo test -p arum-persistence --test workflow_lab -- --ignored --test-threads=1
fi
