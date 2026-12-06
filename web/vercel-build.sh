#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
if [[ -f "${CARGO_HOME:-$HOME/.cargo}/env" ]]; then
  source "${CARGO_HOME:-$HOME/.cargo}/env"
fi
rustup toolchain install 1.99.1 --profile minimal --target wasm32-unknown-unknown
export RUSTUP_TOOLCHAIN=1.99.1
unset ATLAS_FEATURES
bash web/build.sh
