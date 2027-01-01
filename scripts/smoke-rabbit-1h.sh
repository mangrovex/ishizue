#!/usr/bin/env bash
# Disposable lab only, after verify-1h.sh --backend seeded outbox.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
set -a; source ./.env; set +a
unset ARUM_WEBHOOK_URL ARUM_WEBHOOK_IP ARUM_WEBHOOK_SECRET_HEX ARUM_WEBHOOK_SECRET_HEX_FILE
q(){ lab_compose exec -T postgres psql -X -A -t -v ON_ERROR_STOP=1 -U postgres -d arum -c "$1"; }
[[ "$(q "SELECT count(*) FROM arum.integration_outbox WHERE tenant_id=1 AND company_id=1 AND status='pending'")" -gt 0 ]] || { echo "Need pending lab events"; exit 2; }
cargo build --locked -p arum-integration
target/debug/arum-integration &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
for ((i=0;i<90;i++)); do
 kill -0 "$pid" || { echo "Worker exited unexpectedly"; exit 1; }
 todo=$(q "SELECT count(*) FROM arum.integration_outbox o WHERE o.tenant_id=1 AND o.company_id=1 AND (o.status<>'sent' OR NOT EXISTS(SELECT 1 FROM arum.integration_inbox i WHERE i.tenant_id=o.tenant_id AND i.company_id=o.company_id AND i.event_id=o.event_id))")
 if [[ "$todo" == 0 ]]; then
  lab_compose exec -T rabbitmq rabbitmqctl list_queues -p arum-lab name messages consumers
  echo "Lab scope outbox confirmed and inbox persisted"
  exit 0
 fi
 sleep 2
done
echo "Timed out: inspect dead/remaining rows"; exit 1
