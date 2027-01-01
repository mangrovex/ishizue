#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1f.py
(cd apps/arum-web && npm ci && npm run build && npm test)
if [[ "${1:-}" == "--backend" ]]; then
  # fresh isolated lab only, run lab-up.sh before this.
  set -a; source ./.env; set +a
  cargo run -p arum-persistence --bin migrate
  cargo run -p arum-persistence --bin install_application -- 1 101 applications/operations.json
  cargo run -p arum-persistence --bin install_application -- 2 102 applications/operations.json
  bash scripts/verify-1d.sh
fi
