#!/usr/bin/env bash
# Desktop QA: JNI smoke test + PNG previews rendered with the app's decoder.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"; root="$here/../.."
cd "$root"
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"
lang="${1:-es}"
cargo build --release -q
mkdir -p out/qa-classes out/previews
javac -nowarn -d out/qa-classes android/java/dev/hashatlas/game/Native.java android/java/dev/hashatlas/game/DrawList.java qa/desktop/dev/hashatlas/game/*.java
java -Djava.awt.headless=true --enable-native-access=ALL-UNNAMED -cp out/qa-classes dev.hashatlas.game.Smoke target/release/libhash_atlas.so android/assets out/previews
rm -f out/previews/*.bin
cargo run --release -q --example preview "$lang"
java -Djava.awt.headless=true -cp out/qa-classes dev.hashatlas.game.Preview android/assets out/previews
