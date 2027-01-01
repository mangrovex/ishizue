#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
bash scripts/observability-up.sh
lab_observability_compose exec -T prometheus promtool check config /etc/prometheus/prometheus.yml
lab_observability_compose exec -T prometheus promtool check rules /etc/prometheus/alerts.yml
bash scripts/smoke-observability.sh
