#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1i.py
python3 -m unittest discover -s ops/tests -v
if [[ "${1:-}" == "--backend" ]];then
 cargo check --workspace
 cargo test -p arum-ops
 bash scripts/verify-1h.sh --backend
 bash scripts/smoke-rabbit-1h.sh
 bash scripts/smoke-observability.sh
fi
