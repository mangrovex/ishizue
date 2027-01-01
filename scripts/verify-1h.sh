#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1h.py
if [[ "${1:-}" == "--backend" ]]; then
  cargo check --workspace
  cargo test -p arum-integration
  bash scripts/verify-1g.sh --backend
  set -a; source ./.env; set +a
  cargo test -p arum-integration -- --ignored --test-threads=1
else
  bash scripts/verify-1g.sh
fi
