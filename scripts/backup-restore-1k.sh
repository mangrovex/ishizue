#!/usr/bin/env bash
# Restores only a NEW database within the disposable local lab. No production access.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
[[ "${1:-}" == "--confirm-disposable-lab" ]] || exit 2
set -a; source ./.env; set +a
[[ "${COMPOSE_PROJECT_NAME:-}" == "$(lab_project)" ]] || exit 2
[[ "$(docker context inspect --format '{{.Endpoints.docker.Host}}')" == unix://* ]] || { echo "Only local Unix Docker context accepted";exit 2; }
umask 077
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
q(){ lab_compose exec -T postgres psql -X -A -t -v ON_ERROR_STOP=1 -U postgres -d "$1" -c "$2"; }
[[ "$(q arum "SELECT count(*) FROM pg_database WHERE datname='arum_restore_1k'")" == 0 ]] || { echo "Restore DB exists; refusing overwrite";exit 2; }
lab_compose exec -T postgres pg_dump -U postgres -d arum -Fc > "$temp/arum.dump"
test -s "$temp/arum.dump"
lab_compose exec -T postgres createdb -U postgres -O arum_migrator arum_restore_1k
q postgres "REVOKE CONNECT ON DATABASE arum_restore_1k FROM PUBLIC" >/dev/null
lab_compose exec -T postgres pg_restore --exit-on-error -U postgres -d arum_restore_1k < "$temp/arum.dump"
for t in quotation sales_order dynamic_record workflow_instance integration_outbox integration_inbox governance_event security_restriction business_master country_profile crm_opportunity;do
 a=$(q arum "SELECT count(*) FROM arum.$t")
 b=$(q arum_restore_1k "SELECT count(*) FROM arum.$t")
 [[ "$a" == "$b" ]] || { echo "Restore row-count mismatch: $t";exit 1; }
done
sql="SELECT count(*) FROM pg_class c JOIN pg_namespace n ON c.relnamespace=n.oid WHERE n.nspname='arum' AND c.relforcerowsecurity"
[[ "$(q arum "$sql")" == "$(q arum_restore_1k "$sql")" ]]
echo "Disposable restore row counts and FORCE RLS flags match; restored database retained for review, dump removed."
