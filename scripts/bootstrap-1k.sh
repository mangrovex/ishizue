#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/lab-env.py
bash scripts/lab-up.sh
