#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || { echo "Cargo required"; exit 2; }
command -v rustc >/dev/null || { echo "rustc required"; exit 2; }
test -f .env || { echo "Run lab-env.py and lab-up.sh first"; exit 2; }
set -a
source ./.env
set +a
rustc --version
cargo --version
cargo run -p arum-persistence --bin migrate # repeat migration check
cargo test --workspace
cargo test -p arum-persistence -- --ignored --test-threads=1
cargo run -p arum-demo
echo "Lab cases executed. Review results before any promotion."
echo "Optional follow-up: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings"
