#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
test -f .env || { echo "Create fresh Phase 1I .env first"; exit 2; }
lab_observability_compose up -d otel jaeger prometheus alertmanager grafana
echo "Local observability services started"
