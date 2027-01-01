#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || { echo "Cargo required"; exit 2; }
command -v rustc >/dev/null || { echo "rustc required"; exit 2; }
test -f .env || { echo "Create fresh 1C lab first"; exit 2; }
set -a
source ./.env
set +a
test -n "${ARUM_META_URL:-}" || { echo "Missing Phase 1C role URL"; exit 2; }
rustc --version
cargo --version
cargo run -p arum-persistence --bin migrate
cargo test --workspace
cargo test -p arum-persistence -- --ignored --test-threads=1 --skip workflow_atomic_approval_and_bypass
# Requires tenant 1 metadata registry still empty; deliberately no reset or deletion.
cargo test -p arum-metadata -- --ignored --test-threads=1
cargo run -p arum-meta-cli -- plan modules/sales.core modules/sales.review
echo "Review test output and lockfile before promotion."
