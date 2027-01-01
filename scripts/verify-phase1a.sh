#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v rustc >/dev/null || { echo "Falta rustc; instalar Rust desde rustup.rs"; exit 2; }
command -v cargo >/dev/null || { echo "Falta cargo"; exit 2; }
rustc --version
cargo --version
# Compilar y correr pruebas antes de los controles opcionales de estilo.
cargo test --workspace --offline
cargo run --offline -p arum-demo
if cargo fmt --version >/dev/null 2>&1; then
  cargo fmt --all -- --check || { echo "Formato no conforme; revisar con cargo fmt --all"; exit 3; }
else
  echo "rustfmt no disponible: formato no verificado"
fi
if cargo clippy --version >/dev/null 2>&1; then
  cargo clippy --workspace --all-targets --offline -- -D warnings
else
  echo "Clippy no disponible: lint no verificado"
fi
