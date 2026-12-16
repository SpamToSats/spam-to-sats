#!/usr/bin/env bash
# Build Spam to Sats for a browser into out/web (a folder of static files).
#
# Needs: Rust with the wasm32-unknown-unknown target. Nothing else.
#   rustup target add wasm32-unknown-unknown
# Serve the folder with any static web server; it must be http(s), not file://
#   python3 -m http.server -d out/web 8080
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"; root="$here/.."
cd "$root"
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"
case "${1:-}" in
  "") out="$root/out/web" ;;
  --ios)
    out="$root/out/ios/web"
    ATLAS_FEATURES="${ATLAS_FEATURES:+$ATLAS_FEATURES,}ios_app"
    ;;
  *) echo "usage: bash web/build.sh [--ios]" >&2; exit 2 ;;
esac
cargo build --profile web --target wasm32-unknown-unknown --lib ${ATLAS_FEATURES:+--features "$ATLAS_FEATURES"}
rm -rf "$out"; mkdir -p "$out/fonts" "$out/media" "$out/vo"
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web/hash_atlas.wasm" "$out/"
cp web/index.html web/atlas.js "$out/"
cp android/res/drawable/icon.png "$out/favicon.png"
cp LICENSE "$out/LICENSE.txt"
# Digital Asset Links: the site states that the Android app (dev.hashatlas.game) is its own.
if [[ "${1:-}" != "--ios" ]]; then mkdir -p "$out/.well-known"; cp web/.well-known/assetlinks.json "$out/.well-known/"; cp web/play-verification.txt "$out/"; fi
cp android/assets/fonts/*.ttf android/assets/fonts/OFL-*.txt "$out/fonts/"
cp android/assets/media/*.wav android/assets/media/music.m4a "$out/media/"
cp -R android/assets/vo/. "$out/vo/"
du -sh "$out" | sed 's/^/built: /'
