#!/usr/bin/env bash
# Build Hash Atlas for a browser into out/web (a folder of static files).
#
# Needs: Rust with the wasm32-unknown-unknown target. Nothing else.
#   rustup target add wasm32-unknown-unknown
# Serve the folder with any static web server; it must be http(s), not file://
#   python3 -m http.server -d out/web 8080
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"; root="$here/.."
cd "$root"
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"
cargo build --profile web --target wasm32-unknown-unknown --lib ${ATLAS_FEATURES:+--features "$ATLAS_FEATURES"}
out="$root/out/web"
rm -rf "$out"; mkdir -p "$out/fonts" "$out/media" "$out/vo"
cp target/wasm32-unknown-unknown/web/hash_atlas.wasm "$out/"
cp web/index.html web/atlas.js "$out/"
cp android/assets/fonts/*.ttf android/assets/fonts/OFL-*.txt "$out/fonts/"
cp android/assets/media/*.wav "$out/media/"
cp android/assets/vo/*.ogg "$out/vo/"
du -sh "$out" | sed 's/^/built: /'
