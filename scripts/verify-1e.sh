#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1e.py
# Node dependencies installed from the locked tree; requires authorized npm access.
(cd apps/arum-web && npm ci && npm run build && npm test)
# Only on request, in a FRESH SQL lab; mutation tests populate synthetic data.
if [[ "${1:-}" == "--backend" ]]; then
  bash scripts/verify-1d.sh
fi
