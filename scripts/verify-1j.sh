#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/validate-1j.py
python3 -m unittest discover -s ops/tests -v
if [[ "${1:-}" == "--backend" ]];then
 cargo check --workspace
 cargo test -p arum-security
 set -a; source ./.env; set +a
 cargo test -p arum-persistence --test governance_lab -- --ignored --test-threads=1
fi
