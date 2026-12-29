#!/usr/bin/env bash
# Build Spam to Sats as a signed APK (arm64-v8a). See docs/BUILD-ANDROID.md.
#
# Works on an aarch64 Linux host (for example Ubuntu in Termux/proot) without
# the x86_64-only Android SDK binaries:
#   - Rust + target aarch64-linux-android and wasm32-unknown-unknown
#   - system clang/lld + the NDK r27c sysroot (linker wrapper below)
#   - javac (JDK 17+), d8.jar and apksigner.jar from build-tools 35
#   - aapt (v1) + android.jar API 30 for resources, android.jar API 35 for javac
#   - zipalign, zip
# Override locations with the variables below.
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
cd "$here"

SDK="${ATLAS_SDK:-$HOME/android}"
NDK="${ATLAS_NDK:-$SDK/android-ndk-r27c/toolchains/llvm/prebuilt/linux-x86_64}"
JAR_JAVAC="${ATLAS_JAR_JAVAC:-$SDK/android-35/android.jar}"
JAR_AAPT="${ATLAS_JAR_AAPT:-$SDK/android-11/android.jar}"
D8="${ATLAS_D8:-$SDK/android-15/lib/d8.jar}"
APKSIGNER="${ATLAS_APKSIGNER:-$SDK/android-15/lib/apksigner.jar}"
KEYDIR="${ATLAS_KEYDIR:-$here/../hash-atlas-2-keys}"
VERSION="$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' android/AndroidManifest.xml)"
OUT="$here/out"
STAGE="$OUT/stage"

[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"

# Linker wrapper: host clang targeting Android with the NDK sysroot.
LINKER="$OUT/aarch64-linux-android26-clang"
mkdir -p "$OUT"
cat > "$LINKER" <<EOF
#!/bin/sh
RT=\$(ls -d "$NDK"/lib/clang/*/lib/linux/aarch64 | head -1)
exec clang --target=aarch64-linux-android26 --sysroot="$NDK/sysroot" -fuse-ld=lld -L"\$RT" "\$@"
EOF
chmod +x "$LINKER"

echo "== 1/6 simulation core (wasm)"
(cd core && cargo build --release --target wasm32-unknown-unknown --features host_hash)
cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm

echo "== 2/6 tests"
if [[ "${ATLAS_SKIP_TESTS:-0}" != 1 ]]; then
  (cd core && cargo test --release -q -- --test-threads=1)
  cargo test --release -q -- --test-threads=1
  # JNI smoke test on a desktop JVM with the same Native/DrawList classes as the app.
  cargo build --release -q
  mkdir -p "$OUT/qa-classes" "$OUT/previews"
  javac -nowarn -d "$OUT/qa-classes" android/java/dev/hashatlas/game/Native.java android/java/dev/hashatlas/game/DrawList.java qa/desktop/dev/hashatlas/game/*.java
  java -Djava.awt.headless=true --enable-native-access=ALL-UNNAMED -cp "$OUT/qa-classes" dev.hashatlas.game.Smoke target/release/libhash_atlas.so android/assets "$OUT/previews"
fi

echo "== 3/6 native library (aarch64-linux-android)"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LINKER"
# No path of the build machine goes into the library: the last matching
# prefix wins, so a CARGO_HOME placed anywhere under $HOME reads as /cargo.
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 --remap-path-prefix=$HOME=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$here=/src"
# Google Play does not allow the donation screen: the APK is built without it.
cargo build --release --target aarch64-linux-android --features no_donations

echo "== 4/6 java + dex"
rm -rf "$STAGE"; mkdir -p "$STAGE/classes" "$STAGE/dex" "$STAGE/manifest" "$STAGE/lib/arm64-v8a"
javac --release 8 -nowarn -encoding UTF-8 -classpath "$JAR_JAVAC" -d "$STAGE/classes" $(find android/java -name '*.java')
java -cp "$D8" com.android.tools.r8.D8 --release --min-api 26 --lib "$JAR_JAVAC" --output "$STAGE/dex" $(find "$STAGE/classes" -name '*.class')

echo "== 5/6 package"
cp android/AndroidManifest.xml "$STAGE/manifest/AndroidManifest.xml"
aapt package -f -M "$STAGE/manifest/AndroidManifest.xml" -S android/res -A android/assets -I "$JAR_AAPT" \
  -F "$STAGE/unsigned.apk" -0 ogg -0 wav -0 m4a -0 arsc
cp "$STAGE/dex/classes.dex" "$STAGE/classes.dex"
cp target/aarch64-linux-android/release/libhash_atlas.so "$STAGE/lib/arm64-v8a/"
(cd "$STAGE" && zip -q unsigned.apk classes.dex && zip -q -0 unsigned.apk lib/arm64-v8a/libhash_atlas.so)
if ! zipalign -P 16 -f 4 "$STAGE/unsigned.apk" "$STAGE/aligned.apk" 2>/dev/null; then
  zipalign -f 4 "$STAGE/unsigned.apk" "$STAGE/aligned.apk"
fi

echo "== 6/6 sign"
mkdir -p "$KEYDIR"; chmod 700 "$KEYDIR"
KEY="$KEYDIR/hash-atlas-2.jks"; PASS="$KEYDIR/password"
if [[ ! -f "$KEY" ]]; then
  head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n' > "$PASS"; chmod 600 "$PASS"
  keytool -genkeypair -keystore "$KEY" -storetype PKCS12 -storepass:file "$PASS" -alias atlas2 \
    -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=Spam to Sats" >/dev/null 2>&1
fi
DST="$OUT/Spam-to-Sats-$VERSION.apk"
java --enable-native-access=ALL-UNNAMED -jar "$APKSIGNER" sign --ks "$KEY" --ks-key-alias atlas2 --ks-pass "file:$PASS" --out "$DST" "$STAGE/aligned.apk"
java --enable-native-access=ALL-UNNAMED -jar "$APKSIGNER" verify "$DST"
rm -f "$DST.idsig"
ls -la "$DST"; sha256sum "$DST"
