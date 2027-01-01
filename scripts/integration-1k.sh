#!/usr/bin/env bash
# Only after verified fresh Phase 1K lab bootstrap; locked builds, no external webhook.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/lab-compose.sh
[[ "${1:-}" == "--confirm-disposable-lab" ]] || exit 2
set -a; source ./.env; set +a
[[ "${COMPOSE_PROJECT_NAME:-}" == "$(lab_project)" ]] || exit 2
unset ARUM_WEBHOOK_URL ARUM_WEBHOOK_IP ARUM_WEBHOOK_SECRET_HEX ARUM_WEBHOOK_SECRET_HEX_FILE
cargo run --locked -p arum-persistence --bin install_application -- 1 101 applications/operations.json
cargo run --locked -p arum-persistence --bin install_application -- 2 102 applications/operations.json
lab_compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-crm-lab.sql
# The declarative tests need the pre-workflow state. Run the entire
# workflow_lab target only after the workflow and second supervisor exist.
persistence_targets=(--lib --bins)
for test_file in crates/arum-persistence/tests/*.rs; do
    target=${test_file##*/}
    target=${target%.rs}
    [[ "$target" == workflow_lab ]] || persistence_targets+=(--test "$target")
done
cargo test --locked -p arum-persistence "${persistence_targets[@]}" -- --ignored --test-threads=1
cargo test --locked -p arum-metadata -- --ignored --test-threads=1
cargo run --locked -p arum-meta-cli -- plan modules/sales.core modules/sales.review
lab_compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-oidc-test.sql
cargo test --locked -p arum-api -- --ignored --test-threads=1
cargo run --locked -p arum-persistence --bin install_workflow -- 1 101 workflows/operations-approval.json
lab_compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U postgres -d arum < infra/postgres/seed-workflow-lab.sql
cargo test --locked -p arum-persistence --test workflow_lab -- --ignored --test-threads=1
cargo test --locked -p arum-integration -- --ignored --test-threads=1
bash scripts/smoke-rabbit-1h.sh
