#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
[[ "${1:-}" == "--confirm-disposable-lab" ]] || { echo "Explicit disposable lab confirmation required"; exit 2; }
set -a; source ./.env; set +a
[[ "${COMPOSE_PROJECT_NAME:-}" == "$(lab_project)" ]] || { echo "Wrong project"; exit 2; }
unset ARUM_WEBHOOK_URL ARUM_WEBHOOK_IP ARUM_WEBHOOK_SECRET_HEX ARUM_WEBHOOK_SECRET_HEX_FILE
cargo build --locked -p arum-integration
# Verify real API/domain transaction remains possible without broker; all resulting outbox rows remain durable.
lab_compose stop rabbitmq
trap 'lab_compose start rabbitmq >/dev/null || true' EXIT
cargo test --locked -p arum-integration -- --ignored --test-threads=1
python3 - <<'PY'
import subprocess
r=subprocess.run(["target/debug/arum-integration"],timeout=35)
if r.returncode==0:raise SystemExit("Expected broker connection failure")
print("Worker failed closed with broker unavailable")
PY
lab_compose up -d --wait rabbitmq
trap - EXIT
bash scripts/smoke-rabbit-1h.sh
